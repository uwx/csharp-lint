//! Backward liveness of local variables, computed on the syntax tree.
//!
//! Walks a function body from its end to its start and tracks which variables may still be read.
//! Whenever the exact order of events is unclear the variable counts as live, so a write reported
//! as dead really is one.

use crate::semantic::bind::{LocalKind, LocalRef, Model, Sym};
use crate::semantic::symbol::Flags;
use crate::syntax::{Field, Kind, Node};
use rustc_hash::{FxHashMap, FxHashSet};

type Set = Vec<u64>;

fn union(a: &mut Set, b: &Set) {
    a.iter_mut().zip(b).for_each(|(x, y)| *x |= y);
}

#[derive(Default)]
pub struct Liveness<'a> {
    /// Declarators and assignments whose value nothing reads.
    pub dead: FxHashSet<Node<'a>>,
    /// `out` arguments whose value nothing reads.
    pub dead_out: FxHashSet<Node<'a>>,
    /// Parameters whose argument is overwritten before anything reads it.
    pub dead_parameters: FxHashSet<LocalRef<'a>>,
    /// Variables the analysis could follow.
    pub tracked: FxHashSet<LocalRef<'a>>,
}

struct Flow<'a, 'm> {
    model: &'m Model<'a>,
    index: FxHashMap<LocalRef<'a>, usize>,
    breaks: Set,
    continues: Set,
    returns: Set,
    /// Live where an exception thrown here may land.
    handler: Set,
    /// Live at each label.
    labels: FxHashMap<&'a str, Set>,
    record: bool,
    dead: FxHashSet<Node<'a>>,
    dead_out: FxHashSet<Node<'a>>,
}

/// Runs the analysis on every function in the file.
pub fn liveness<'a>(model: &Model<'a>) -> Liveness<'a> {
    let mut out = Liveness::default();
    let mut excluded: FxHashSet<LocalRef<'a>> = FxHashSet::default();
    let mut owners: FxHashMap<LocalRef<'a>, Option<Node<'a>>> = FxHashMap::default();
    for l in model.locals() {
        let owner = l.function();
        owners.insert(l, owner);
        let plain = matches!(
            l.kind,
            LocalKind::Local | LocalKind::Parameter | LocalKind::LambdaParameter | LocalKind::Out | LocalKind::Pattern | LocalKind::Deconstruction
        );
        if !plain || l.flags.any(Flags::REF | Flags::OUT | Flags::IN) || owner.is_none_or(|o| o.kind().is_type_declaration()) {
            excluded.insert(l);
        }
    }
    for (n, info) in model.nodes() {
        let Sym::Local(l) = info.sym else { continue };
        if !n.is(Kind::Identifier) {
            continue;
        }
        let captured = n
            .ancestors()
            .find(|a| a.kind().is_function_boundary() || a.is(Kind::AccessorDeclaration) || a.kind().is_member_declaration() || a.is(Kind::GlobalStatement))
            != owners.get(&l).copied().flatten();
        let whole = n.outer_paren();
        let aliased = whole.parent().is_some_and(|p| match p.kind() {
            Kind::RefExpression => true,
            Kind::PrefixUnaryExpression => p.op() == "&",
            Kind::Argument => p.has_modifier("ref") || p.has_modifier("in"),
            _ => false,
        });
        if captured || aliased {
            excluded.insert(l);
        }
    }
    let mut functions: FxHashMap<Node<'a>, Vec<LocalRef<'a>>> = FxHashMap::default();
    for (l, owner) in owners {
        if let Some(o) = owner.filter(|_| !excluded.contains(&l)) {
            functions.entry(o).or_default().push(l);
        }
    }
    for (function, locals) in functions {
        let Some(body) = function.body() else { continue };
        let jumps = body.walk_same_function().any(|n| n.is(Kind::GotoStatement));
        let empty = vec![0; locals.len().div_ceil(64)];
        let mut flow = Flow {
            model,
            index: locals.iter().enumerate().map(|(i, l)| (*l, i)).collect(),
            breaks: empty.clone(),
            continues: empty.clone(),
            returns: empty.clone(),
            handler: empty.clone(),
            labels: FxHashMap::default(),
            record: !jumps,
            dead: FxHashSet::default(),
            dead_out: FxHashSet::default(),
        };
        if jumps {
            // What is live at a label is only known once the code behind it has been seen.
            loop {
                let known = flow.labels.clone();
                flow.visit(body, empty.clone());
                if flow.labels == known {
                    break;
                }
            }
            flow.record = true;
        }
        let entry = flow.visit(body, empty);
        let unread = |l: &&LocalRef<'a>| flow.local_index(l).is_some_and(|i| entry[i / 64] >> (i % 64) & 1 == 0);
        out.dead_parameters.extend(locals.iter().filter(|l| l.kind == LocalKind::Parameter).filter(unread));
        out.dead.extend(flow.dead);
        out.dead_out.extend(flow.dead_out);
        out.tracked.extend(locals);
    }
    out
}

impl<'a, 'm> Flow<'a, 'm> {
    fn local_index(&self, local: LocalRef<'a>) -> Option<usize> {
        self.index.get(&local).copied()
    }

    fn local(&self, node: Node<'a>) -> Option<usize> {
        let node = node.unparen();
        match self.model.sym(node) {
            Sym::Local(l) if node.is(Kind::Identifier) => self.index.get(&l).copied(),
            _ => None,
        }
    }

    fn kill(&mut self, local: usize, state: &mut Set) {
        state[local / 64] &= !(1 << (local % 64));
        let handler = self.handler[local / 64];
        state[local / 64] |= handler & (1 << (local % 64));
    }

    fn write(&mut self, at: Node<'a>, local: usize, state: &mut Set) {
        let live = (state[local / 64] | self.handler[local / 64]) >> (local % 64) & 1 == 1;
        if !live && self.record {
            self.dead.insert(at);
        }
        self.kill(local, state);
    }

    fn opt(&mut self, node: Option<Node<'a>>, state: Set) -> Set {
        match node {
            Some(n) => self.visit(n, state),
            None => state,
        }
    }

    fn sequence(&mut self, nodes: impl IntoIterator<Item = Node<'a>>, mut state: Set) -> Set {
        let nodes: Vec<Node<'a>> = nodes.into_iter().collect();
        for n in nodes.into_iter().rev() {
            state = self.visit(n, state);
        }
        state
    }

    /// A loop whose head runs `head`, then either leaves to `after` or runs the body and `step`.
    fn repeat(
        &mut self,
        body: Option<Node<'a>>,
        after: Set,
        exits: bool,
        mut head: impl FnMut(&mut Self, Set) -> Set,
        mut step: impl FnMut(&mut Self, Set) -> Set,
    ) -> Set {
        let (breaks, continues, record) = (std::mem::replace(&mut self.breaks, after.clone()), self.continues.clone(), self.record);
        self.record = false;
        let start = if exits { after } else { vec![0; self.handler.len()] };
        let mut at_head = head(self, start.clone());
        loop {
            let mut turn = |me: &mut Self| {
                let next = step(me, at_head.clone());
                me.continues = next.clone();
                let mut entry = me.opt(body, next);
                union(&mut entry, &start);
                head(me, entry)
            };
            let mut new = turn(self);
            union(&mut new, &at_head);
            if new == at_head {
                self.record = record;
                if record {
                    turn(self);
                }
                break;
            }
            at_head = new;
        }
        self.breaks = breaks;
        self.continues = continues;
        at_head
    }

    /// Live before `node` when `after` is live behind it.
    fn visit(&mut self, node: Node<'a>, after: Set) -> Set {
        if node.kind().is_statement() {
            let mut before = self.statement(node, after);
            union(&mut before, &self.handler);
            return before;
        }
        self.expression(node, after)
    }

    fn statement(&mut self, node: Node<'a>, after: Set) -> Set {
        let always = |c: Option<Node<'a>>| c.is_none_or(|c| c.unparen().text() == "true");
        match node.kind() {
            Kind::LocalFunctionStatement | Kind::EmptyStatement => after,
            Kind::IfStatement => {
                let mut state = self.opt(node.child(Field::Alternative).and_then(Node::body), after.clone());
                let then = self.opt(node.child(Field::Consequence), after);
                union(&mut state, &then);
                self.opt(node.condition(), state)
            }
            Kind::WhileStatement => {
                let condition = node.condition();
                self.repeat(node.body(), after, !always(condition), |me, s| me.opt(condition, s), |_, s| s)
            }
            Kind::DoStatement => {
                // The condition sits between the body and the next turn.
                let (condition, body) = (node.condition(), node.body());
                let exits = !always(condition);
                let end = after.clone();
                let (breaks, continues, record) = (std::mem::replace(&mut self.breaks, after.clone()), self.continues.clone(), self.record);
                self.record = false;
                let mut entry: Set = vec![0; self.handler.len()];
                loop {
                    let turn = |me: &mut Self, entry: &Set| {
                        let mut s = entry.clone();
                        if exits {
                            union(&mut s, &end);
                        }
                        let s = me.opt(condition, s);
                        me.continues = s.clone();
                        me.opt(body, s)
                    };
                    let mut new = turn(self, &entry);
                    union(&mut new, &entry);
                    if new == entry {
                        self.record = record;
                        if record {
                            turn(self, &entry);
                        }
                        break;
                    }
                    entry = new;
                }
                self.breaks = breaks;
                self.continues = continues;
                entry
            }
            Kind::ForStatement => {
                let condition = node.condition();
                let updates: Vec<Node<'a>> = node.children().filter(|c| c.field() == Field::Update).collect();
                let setup: Vec<Node<'a>> = node.named().filter(|c| !matches!(c.field(), Field::Update | Field::Condition | Field::Body)).collect();
                let state = self.repeat(node.body(), after, !always(condition), |me, s| me.opt(condition, s), |me, s| me.sequence(updates.iter().copied(), s));
                self.sequence(setup, state)
            }
            Kind::ForeachStatement => {
                let state = self.repeat(node.body(), after, true, |_, s| s, |_, s| s);
                self.opt(node.expr(), state)
            }
            Kind::SwitchStatement => {
                let breaks = std::mem::replace(&mut self.breaks, after.clone());
                let mut state = after;
                let sections: Vec<Node<'a>> =
                    node.descendants().filter(|n| n.is(Kind::SwitchSection) && n.ancestor(Kind::SwitchStatement) == Some(node)).collect();
                for s in sections {
                    let end = vec![0; self.handler.len()];
                    let entry = self.sequence(s.named(), end);
                    union(&mut state, &entry);
                }
                self.breaks = breaks;
                self.opt(node.condition().or_else(|| node.expr()), state)
            }
            Kind::LabeledStatement => {
                let state = self.opt(node.body(), after);
                if let Some(name) = node.name() {
                    let known = self.labels.entry(name.text()).or_insert_with(|| vec![0; state.len()]);
                    union(known, &state);
                }
                state
            }
            Kind::GotoStatement => match node.name() {
                Some(name) => self.labels.get(name.text()).cloned().unwrap_or_else(|| vec![0; self.handler.len()]),
                // `goto case` may continue in any section.
                None => vec![!0; self.handler.len()],
            },
            Kind::BreakStatement => self.breaks.clone(),
            Kind::ContinueStatement => self.continues.clone(),
            Kind::ReturnStatement => {
                let state = self.returns.clone();
                self.opt(node.expr(), state)
            }
            Kind::ThrowStatement => {
                let state = self.handler.clone();
                self.opt(node.expr(), state)
            }
            Kind::YieldStatement if node.has(Kind::KwBreak) => self.returns.clone(),
            Kind::TryStatement => self.try_statement(node, after),
            _ => self.sequence(node.named(), after),
        }
    }

    fn try_statement(&mut self, node: Node<'a>, after: Set) -> Set {
        let outer = (self.breaks.clone(), self.continues.clone(), self.returns.clone(), self.handler.clone());
        let mut exit = after;
        if let Some(finally) = node.find(Kind::FinallyClause) {
            // Every way out of the statement runs the block first.
            for s in [&outer.0, &outer.1, &outer.2, &outer.3] {
                union(&mut exit, s);
            }
            exit = self.opt(finally.body().or_else(|| finally.find(Kind::Block)), exit);
            self.breaks = exit.clone();
            self.continues = exit.clone();
            self.returns = exit.clone();
            self.handler = exit.clone();
        }
        let mut landing = self.handler.clone();
        for c in node.find_all(Kind::CatchClause) {
            let entry = self.sequence(c.named().filter(|n| !n.is(Kind::CatchDeclaration)), exit.clone());
            union(&mut landing, &entry);
        }
        self.handler = landing;
        let state = self.opt(node.body().or_else(|| node.find(Kind::Block)), exit);
        (self.breaks, self.continues, self.returns, self.handler) = outer;
        state
    }

    fn expression(&mut self, node: Node<'a>, mut after: Set) -> Set {
        match node.kind() {
            Kind::LambdaExpression | Kind::AnonymousMethodExpression => after,
            Kind::Identifier => {
                if let Some(l) = self.local(node) {
                    after[l / 64] |= 1 << (l % 64);
                }
                after
            }
            Kind::VariableDeclarator => {
                let value = node.child(Field::Value);
                if let Some(l) = self.model.declared(node).and_then(|l| self.index.get(&l).copied()) {
                    if value.is_some() {
                        self.write(node, l, &mut after);
                    } else {
                        self.kill(l, &mut after);
                    }
                }
                self.opt(value, after)
            }
            Kind::AssignmentExpression => {
                let (Some(left), Some(right)) = (node.left(), node.right()) else { return after };
                if let Some(l) = self.local(left) {
                    match node.op() {
                        "=" => self.write(node, l, &mut after),
                        "??=" => {
                            let kept = after.clone();
                            let mut state = after;
                            self.write(node, l, &mut state);
                            let mut state = self.visit(right, state);
                            union(&mut state, &kept);
                            return self.visit(left, state);
                        }
                        _ => {
                            self.write(node, l, &mut after);
                            after = self.visit(right, after);
                            return self.visit(left, after);
                        }
                    }
                    return self.visit(right, after);
                }
                if left.is(Kind::TupleExpression) && node.op() == "=" {
                    let parts: Vec<Node<'a>> = left.find_all(Kind::Argument).filter_map(Node::expr).collect();
                    for p in &parts {
                        if let Some(l) = self.local(*p) {
                            self.kill(l, &mut after);
                        }
                    }
                    after = self.visit(right, after);
                    return self.sequence(parts.into_iter().filter(|p| self.model.local(p.unparen()).is_none()).collect::<Vec<_>>(), after);
                }
                after = self.visit(right, after);
                self.visit(left, after)
            }
            Kind::PrefixUnaryExpression | Kind::PostfixUnaryExpression if matches!(node.op(), "++" | "--") => {
                let Some(e) = node.expr() else { return after };
                if let Some(l) = self.local(e) {
                    self.write(node, l, &mut after);
                }
                self.visit(e, after)
            }
            Kind::ArgumentList | Kind::BracketedArgumentList => {
                // `out` arguments are written after all arguments have been evaluated.
                let args: Vec<Node<'a>> = node.find_all(Kind::Argument).collect();
                let mut rest = Vec::with_capacity(args.len());
                for a in args {
                    let target = a.expr().filter(|_| a.has_modifier("out"));
                    match target.and_then(|e| self.local(e)) {
                        Some(l) => {
                            let live = (after[l / 64] | self.handler[l / 64]) >> (l % 64) & 1 == 1;
                            if !live && self.record {
                                self.dead_out.insert(a);
                            }
                            self.kill(l, &mut after);
                        }
                        None => rest.push(a),
                    }
                }
                self.sequence(rest, after)
            }
            Kind::BinaryExpression if matches!(node.op(), "&&" | "||" | "??") => {
                let mut state = self.opt(node.right(), after.clone());
                union(&mut state, &after);
                self.opt(node.left(), state)
            }
            Kind::ConditionalExpression => {
                let mut state = self.opt(node.child(Field::Consequence), after.clone());
                let other = self.opt(node.child(Field::Alternative), after);
                union(&mut state, &other);
                self.opt(node.condition(), state)
            }
            Kind::ConditionalAccessExpression => {
                let receiver = node.expr();
                let mut state = self.sequence(node.named().filter(|n| Some(*n) != receiver), after.clone());
                union(&mut state, &after);
                self.opt(receiver, state)
            }
            Kind::SwitchExpression => {
                let mut state = vec![0; self.handler.len()];
                for arm in node.descendants().filter(|n| n.is(Kind::SwitchExpressionArm) && n.ancestor(Kind::SwitchExpression) == Some(node)) {
                    let entry = self.sequence(arm.named(), after.clone());
                    union(&mut state, &entry);
                }
                self.opt(node.expr(), state)
            }
            Kind::AndPattern | Kind::OrPattern | Kind::QueryExpression => {
                let mut state = self.sequence(node.named(), after.clone());
                union(&mut state, &after);
                state
            }
            _ => self.sequence(node.named(), after),
        }
    }
}
