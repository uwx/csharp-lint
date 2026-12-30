//! Definite assignment of the fields of a struct in its constructors.
//!
//! Walks a constructor in execution order with one bit for each field that is certainly assigned.
use cslint_lint::semantic::bind::Model;
use cslint_lint::semantic::symbol::{Const, Flags, MemberKind, MemberRef, TypeRef};
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx};
use cslint_rules_base::compiler_signatures::is_reference_field;
use rustc_hash::FxHashSet;

pub const CHECKS: &[Check] = &[Check {
    ids: &["CS9018", "CS9019", "CS9020", "CS9021", "CS9022", "CS9201"],
    kinds: &[Kind::ConstructorDeclaration, Kind::StructDeclaration, Kind::RecordDeclaration],
    run: constructor,
}];

/// Every bit is set where control never arrives.
type Set = u64;
const NEVER: Set = u64::MAX;

/// A field, or a field of a struct in one.
struct Slot<'a> {
    member: MemberRef<'a>,
    parent: Option<usize>,
    /// The bits of the innermost fields it consists of.
    bits: Set,
}

struct Walk<'a, 'm> {
    model: &'m Model<'a>,
    owner: TypeRef<'a>,
    slots: Vec<Slot<'a>>,
    breaks: Set,
    continues: Set,
    /// Returns that still run a `finally` block.
    pending: Option<Vec<(Node<'a>, Set)>>,
    /// Fields and `this` are reported once.
    seen: FxHashSet<usize>,
    seen_this: bool,
    found: Vec<(&'a str, Node<'a>, String)>,
}

fn is_reference<'a>(m: MemberRef<'a>) -> bool {
    m.is_field() && m.decl.is_some_and(is_reference_field)
}

/// `set => field = value;`
fn custom_setter<'a>(property: Node<'a>) -> bool {
    let setter = property.child(Field::Accessors).into_iter().flat_map(|l| l.find_all(Kind::AccessorDeclaration));
    setter.into_iter().any(|a| matches!(a.name().map(Node::text), Some("set" | "init")) && (a.body().is_some() || a.has(Kind::ArrowExpressionClause)))
}

/// An accessor uses the `field` keyword.
fn keeps_value<'a>(property: Node<'a>) -> bool {
    let named = |n: Node<'a>| n.text() == "field" && n.first_leaf() == n && n.field() != Field::Name;
    property.is(Kind::PropertyDeclaration) && property.child(Field::Accessors).is_some_and(|l| l.descendants().any(named))
}

/// Takes up space in the struct.
fn fills<'a>(m: &MemberRef<'a>) -> bool {
    let event = m.kind == MemberKind::Event && m.decl.is_some_and(|d| d.is(Kind::VariableDeclarator));
    (m.is_field() && !m.is_const() || m.is_property() && (m.flags.has(Flags::AUTO) || m.decl.is_some_and(keeps_value)) || event) && !m.is_static() && !empty(m)
}

/// Structs without fields need no assignment.
fn empty<'a>(m: MemberRef<'a>) -> bool {
    let fields = |t: TypeRef<'a>| t.members().all.iter().any(|f| !f.is_static() && (f.is_field() || f.flags.has(Flags::AUTO)));
    m.ty.def().is_some_and(|t| t.is_source() && t.is_struct() && !fields(t))
}

fn stored<'a>(m: &MemberRef<'a>) -> bool {
    let initialized = m.decl.is_some_and(|d| d.child(Field::Value).is_some() || d.is(Kind::Parameter));
    fills(m) && !initialized
}

/// Adds the fields of the struct, each followed by its own. `None` when there are too many.
fn layout<'a>(t: TypeRef<'a>, parent: Option<usize>, depth: u8, next: &mut u32, slots: &mut Vec<Slot<'a>>) -> Option<()> {
    for m in t.members().all.iter().map(|m| &**m).filter(|m| if parent.is_some() { fills(m) } else { stored(m) }) {
        let at = slots.len();
        slots.push(Slot { member: m, parent, bits: 0 });
        let first = *next;
        let inner = m.ty.def().filter(|d| d.is_source() && d.is_struct() && m.ty.nullable_underlying().is_none() && !is_reference(m) && depth < 4);
        if let Some(d) = inner.filter(|d| d.members().all.iter().any(fills)) {
            layout(d, Some(at), depth + 1, next, slots)?;
        } else {
            *next += 1;
        }
        if *next > 62 {
            return None;
        }
        slots[at].bits = (1 << *next) - (1 << first);
    }
    Some(())
}

fn constructor<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let primary = node.is_any(&[Kind::StructDeclaration, Kind::RecordDeclaration]);
    let owner = if primary { ctx.model.type_at(node) } else { ctx.model.enclosing_type(node) };
    let Some(owner) = owner.filter(|t| t.is_struct()) else { return };
    let body = if primary { node.child(Field::Parameters) } else { node.body().or_else(|| node.find(Kind::ArrowExpressionClause)) };
    let Some(body) = body else { return };
    let jumps = !primary && body.walk().any(|n| n.is_any(&[Kind::GotoStatement, Kind::LabeledStatement]));
    if node.has_modifier("static") || jumps || node.has(Kind::ConstructorInitializer) {
        return;
    }
    let mut slots = Vec::new();
    if layout(owner, None, 0, &mut 0, &mut slots).is_none() || slots.is_empty() {
        return;
    }
    let mut walk = Walk {
        model: ctx.model,
        owner,
        slots,
        breaks: NEVER,
        continues: NEVER,
        pending: None,
        seen: FxHashSet::default(),
        seen_this: false,
        found: Vec::new(),
    };
    let end = match body.kind() {
        _ if primary => 0,
        Kind::ArrowExpressionClause => walk.each(body, 0),
        _ => walk.statement(body, 0),
    };
    if let Some(name) = node.name() {
        walk.leave(name, end);
    }
    for (id, at, name) in walk.found {
        let message = match id {
            "CS9018" | "CS9019" => format!("`{name}` still has its default value here"),
            "CS9020" => "Some fields still have their default values here".to_string(),
            "CS9201" => format!("`{name}` does not refer to anything yet"),
            _ => format!("The constructor can end without assigning {name}"),
        };
        ctx.report(id, at, message);
    }
}

impl<'a, 'm> Walk<'a, 'm> {
    fn leave(&mut self, at: Node<'a>, set: Set) {
        for (id, property) in [("CS9021", true), ("CS9022", false)] {
            let open = self.slots.iter().filter(|f| f.parent.is_none() && set & f.bits != f.bits && f.member.is_property() == property);
            let names: Vec<String> = open.map(|f| format!("`{}`", f.member.name)).collect();
            if !names.is_empty() {
                self.found.push((id, at, names.join(", ")));
            }
        }
    }

    /// The field or field of a field that `X`, `this.X` or `X.Y` names.
    fn slot(&self, node: Node<'a>) -> Option<usize> {
        let node = node.unparen();
        let parent = match node.kind() {
            Kind::Identifier => None,
            Kind::MemberAccessExpression => match node.expr()?.unparen() {
                e if e.is(Kind::This) => None,
                e => Some(self.slot(e)?),
            },
            _ => return None,
        };
        let m = self.model.member(node)?;
        // Only the struct itself may assign its properties one by one.
        if parent.is_some() && !m.is_field() {
            return None;
        }
        self.slots.iter().position(|f| f.parent == parent && std::ptr::eq(f.member, m))
    }

    /// The closest slot that holds the variable, and whether it is the whole of it.
    fn holder(&self, node: Node<'a>) -> Option<(usize, bool)> {
        let mut e = node.unparen();
        let mut whole = true;
        loop {
            if let Some(i) = self.slot(e) {
                return Some((i, whole));
            }
            let field = e.is(Kind::MemberAccessExpression) && self.model.member(e).is_some_and(|m| m.is_field() && !m.is_static() && m.container.is_struct());
            e = e.expr().filter(|_| field)?.unparen();
            whole = false;
        }
    }

    fn read(&mut self, at: Node<'a>, i: usize, set: Set) {
        let f = &self.slots[i];
        if set & f.bits == f.bits || !self.seen.insert(i) {
            return;
        }
        let id = match f.member {
            m if is_reference(m) => "CS9201",
            m if m.is_property() => "CS9018",
            _ => "CS9019",
        };
        self.found.push((id, at, f.member.name.to_string()));
    }

    fn whole(&mut self, at: Node<'a>, set: Set) {
        let missing = self.slots.iter().any(|f| set & f.bits != f.bits);
        if missing && !self.seen_this {
            self.seen_this = true;
            self.found.push(("CS9020", at, String::new()));
        }
    }

    /// Assigns whatever a deconstruction, `out` or `=` writes to.
    fn assign(&mut self, target: Node<'a>, set: Set) -> Set {
        let target = target.unparen();
        if target.is(Kind::TupleExpression) {
            return target.find_all(Kind::Argument).filter_map(Node::expr).fold(set, |s, e| self.assign(e, s));
        }
        if target.is(Kind::This) {
            return NEVER;
        }
        let Some((i, _)) = self.holder(target) else { return self.expression(target, set) };
        let f = &self.slots[i];
        let custom = f.member.is_property() && f.member.decl.is_some_and(custom_setter);
        if custom {
            self.whole(target, set);
            return NEVER;
        }
        set | f.bits
    }

    fn each(&mut self, node: Node<'a>, set: Set) -> Set {
        node.named().fold(set, |s, n| self.any(n, s))
    }

    fn any(&mut self, node: Node<'a>, set: Set) -> Set {
        if node.kind().is_statement() || node.is(Kind::Block) { self.statement(node, set) } else { self.expression(node, set) }
    }

    fn optional(&mut self, node: Option<Node<'a>>, set: Set) -> Set {
        node.map_or(set, |n| self.any(n, set))
    }

    /// Runs the body of a loop and returns what holds behind it.
    fn looped(&mut self, run: impl FnOnce(&mut Self) -> Set) -> Set {
        let outer = (std::mem::replace(&mut self.breaks, NEVER), std::mem::replace(&mut self.continues, NEVER));
        let end = run(self);
        let end = end & self.breaks;
        (self.breaks, self.continues) = outer;
        end
    }

    fn statement(&mut self, node: Node<'a>, set: Set) -> Set {
        match node.kind() {
            Kind::IfStatement => {
                let Some(c) = node.condition() else { return set };
                let (yes, no) = self.condition(c, set);
                let then = self.optional(node.child(Field::Consequence), yes);
                let other = self.optional(node.child(Field::Alternative), no);
                then & other
            }
            Kind::ElseClause => self.each(node, set),
            Kind::WhileStatement => self.looped(|w| {
                let (yes, no) = node.condition().map_or((set, set), |c| w.condition(c, set));
                w.optional(node.body(), yes);
                no
            }),
            Kind::DoStatement => self.looped(|w| {
                let end = w.optional(node.body(), set) & w.continues;
                node.condition().map_or(end, |c| w.condition(c, end).1)
            }),
            Kind::ForStatement => self.looped(|w| {
                let (condition, body) = (node.condition(), node.body());
                let before = condition.or(body).map_or(0, Node::start);
                let start = node.named().take_while(|n| n.end() <= before && Some(*n) != condition).fold(set, |s, n| w.any(n, s));
                let (yes, no) = condition.map_or((start, NEVER), |c| w.condition(c, start));
                let end = w.optional(body, yes) & w.continues;
                let steps =
                    node.named().filter(|n| condition.is_none_or(|c| n.start() >= c.end()) && n.start() >= before && Some(*n) != body && Some(*n) != condition);
                steps.fold(end, |s, n| w.any(n, s));
                no
            }),
            Kind::ForeachStatement => self.looped(|w| {
                let start = w.optional(node.expr(), set);
                w.optional(node.body(), start);
                start
            }),
            Kind::SwitchStatement => {
                let outer = std::mem::replace(&mut self.breaks, NEVER);
                let start = self.optional(node.expr(), set);
                let mut end = NEVER;
                let mut complete = false;
                for section in node.walk_same_function().filter(|n| n.is(Kind::SwitchSection) && n.ancestor(Kind::SwitchStatement) == Some(node)) {
                    complete |= section.children().any(|c| c.text().starts_with("default"));
                    end &= self.each(section, start);
                }
                end &= self.breaks & if complete { NEVER } else { start };
                self.breaks = outer;
                end
            }
            Kind::TryStatement => {
                let finally = node.find(Kind::FinallyClause);
                let outer = if finally.is_some() { self.pending.replace(Vec::new()) } else { None };
                let mut end = node.body().or_else(|| node.find(Kind::Block)).map_or(set, |b| self.statement(b, set));
                for c in node.find_all(Kind::CatchClause) {
                    end &= self.each(c, set);
                }
                let Some(f) = finally else { return end };
                let returns = std::mem::replace(&mut self.pending, outer).unwrap_or_default();
                let after = self.each(f, set);
                for (at, s) in returns {
                    self.returns(at, s | after);
                }
                end | after
            }
            Kind::BreakStatement => {
                self.breaks &= set;
                NEVER
            }
            Kind::ContinueStatement => {
                self.continues &= set;
                NEVER
            }
            Kind::ReturnStatement => {
                let end = self.each(node, set);
                self.returns(node, end);
                NEVER
            }
            Kind::ThrowStatement => {
                self.each(node, set);
                NEVER
            }
            Kind::LocalFunctionStatement => set,
            _ => self.each(node, set),
        }
    }

    fn returns(&mut self, at: Node<'a>, set: Set) {
        match &mut self.pending {
            Some(p) => p.push((at, set)),
            None => self.leave(at, set),
        }
    }

    /// What holds when the condition does and when it does not.
    fn condition(&mut self, node: Node<'a>, set: Set) -> (Set, Set) {
        let node = node.unparen();
        if let Some(Const::Bool(b)) = self.model.constant(node) {
            return if *b { (set, NEVER) } else { (NEVER, set) };
        }
        match (node.kind(), node.op()) {
            (Kind::PrefixUnaryExpression, "!") => {
                let (yes, no) = node.expr().map_or((set, set), |e| self.condition(e, set));
                (no, yes)
            }
            (Kind::BinaryExpression, op @ ("&&" | "||")) => {
                let (Some(l), Some(r)) = (node.left(), node.right()) else { return (set, set) };
                let (yes, no) = self.condition(l, set);
                if op == "&&" {
                    let (y, n) = self.condition(r, yes);
                    (y, no & n)
                } else {
                    let (y, n) = self.condition(r, no);
                    (yes & y, n)
                }
            }
            _ => {
                let end = self.expression(node, set);
                (end, end)
            }
        }
    }

    fn expression(&mut self, node: Node<'a>, set: Set) -> Set {
        if node.kind().is_type() && !node.is(Kind::Identifier) || node.kind().is_lambda() {
            return set;
        }
        match node.kind() {
            Kind::AssignmentExpression => {
                let (Some(l), Some(r)) = (node.left().map(Node::unparen), node.right()) else { return set };
                if l.is_any(&[Kind::This, Kind::TupleExpression]) {
                    let end = self.expression(r, set);
                    return self.assign(l, end);
                }
                let Some((i, whole)) = self.holder(l) else { return self.each(node, set) };
                let member = self.slots[i].member;
                if member.kind == MemberKind::Event && node.op() != "=" {
                    let end = self.expression(r, set);
                    self.whole(l, end);
                    return end;
                }
                let target = is_reference(member) && whole;
                if node.op() != "=" || target && !r.is(Kind::RefExpression) {
                    self.read(l, i, set);
                }
                let end = self.expression(r, set);
                self.assign(l, if node.op() == "??=" { set } else { end })
            }
            Kind::PrefixUnaryExpression if node.op() == "&" => node.expr().map_or(set, |e| self.assign(e, set)),
            Kind::PrefixUnaryExpression | Kind::PostfixUnaryExpression if matches!(node.op(), "++" | "--") => {
                let end = self.each(node, set);
                node.expr().filter(|e| self.holder(*e).is_some()).map_or(end, |e| self.assign(e, end))
            }
            Kind::BinaryExpression if matches!(node.op(), "&&" | "||") => {
                let (yes, no) = self.condition(node, set);
                yes & no
            }
            Kind::BinaryExpression if node.op() == "??" => {
                let start = self.optional(node.left(), set);
                self.optional(node.right(), start);
                start
            }
            Kind::ConditionalExpression => {
                let (yes, no) = node.condition().map_or((set, set), |c| self.condition(c, set));
                let yes = self.optional(node.child(Field::Consequence), yes);
                yes & self.optional(node.child(Field::Alternative), no)
            }
            Kind::ConditionalAccessExpression => {
                let start = self.optional(node.first_named(), set);
                node.named().skip(1).fold(start, |s, n| self.any(n, s));
                start
            }
            Kind::SwitchExpression => {
                let start = self.optional(node.first_named(), set);
                node.find_all(Kind::SwitchExpressionArm).fold(NEVER, |s, a| s & self.each(a, start))
            }
            Kind::ThrowExpression => {
                self.each(node, set);
                NEVER
            }
            Kind::InvocationExpression if node.expr().is_some_and(|e| e.text() == "nameof") => set,
            Kind::Argument if node.has_modifier("out") => node.expr().map_or(set, |e| self.assign(e, set)),
            Kind::Argument if node.has_modifier("ref") => {
                let end = self.each(node, set);
                let known = node.expr().filter(|e| e.unparen().is(Kind::This) || self.holder(*e).is_some());
                known.map_or(end, |e| self.assign(e, end))
            }
            Kind::This => {
                self.whole(node, set);
                set
            }
            Kind::MemberAccessExpression => {
                if let Some((i, _)) = self.holder(node) {
                    self.read(node, i, set);
                    return set;
                }
                let Some(e) = node.expr() else { return set };
                let end = self.expression(e, set);
                self.called(e, node, end)
            }
            Kind::Identifier | Kind::GenericName if node.field() != Field::Name => {
                if let Some(i) = self.slot(node) {
                    self.read(node, i, set);
                    return set;
                }
                let own = |m: MemberRef<'a>| {
                    !m.is_static()
                        && !matches!(m.kind, MemberKind::Constructor | MemberKind::Field)
                        && m.decl.is_none_or(|d| !d.is(Kind::LocalFunctionStatement))
                };
                let inherited = |m: MemberRef<'a>| std::ptr::eq(m.container, self.owner) || !m.container.is_source();
                let used = self.model.member(node).filter(|m| own(m) && inherited(m) && !self.unused(m));
                let Some(m) = used else { return set };
                self.whole(node, set);
                if std::ptr::eq(m.container, self.owner) { NEVER } else { set }
            }
            _ => self.each(node, set),
        }
    }

    /// A member of a struct gets a reference to it, which counts as assigning it.
    fn called(&self, receiver: Node<'a>, access: Node<'a>, set: Set) -> Set {
        let by_reference = self.model.member(access).is_some_and(|m| !m.is_static() && !m.is_field() && m.container.is_struct());
        match self.holder(receiver) {
            _ if !by_reference => set,
            Some((i, _)) => set | self.slots[i].bits,
            None if receiver.unparen().is(Kind::This) => NEVER,
            None => set,
        }
    }

    /// Stored members that the analysis leaves out do not need the rest of `this`.
    fn unused(&self, m: MemberRef<'a>) -> bool {
        m.is_field() || m.flags.has(Flags::AUTO)
    }
}
