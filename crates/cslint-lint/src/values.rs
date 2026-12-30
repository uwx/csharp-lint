//! Forward analysis of what local variables may hold: integer ranges, booleans and `null`.
//!
//! Walks every function in execution order and splits the state at conditions. A condition with
//! only one possible outcome is reported. Whatever the analysis cannot follow may hold anything.

use crate::semantic::bind::{LocalKind, LocalRef, Model, Sym};
use crate::semantic::symbol::{Const, Flags, MemberKind, Param, Special, TypeKind};
use crate::semantic::ty::{Ann, Ty, TyKind};
use crate::syntax::{Field, Kind, Node};
use rustc_hash::{FxHashMap, FxHashSet};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Value {
    Any,
    /// Null on some path.
    Maybe,
    Null,
    NotNull,
    Bool(bool),
    /// A boolean known from an enclosing condition instead of an assignment.
    Tested(bool),
    /// Between the first two, without the third.
    Int(i128, i128, Option<i128>),
}

impl Value {
    /// Drops an excluded number at the edge and rejects empty ranges.
    fn int(mut low: i128, mut high: i128, not: Option<i128>) -> Option<Value> {
        if not == Some(low) {
            low += 1;
        }
        if not == Some(high) {
            high -= 1;
        }
        (low <= high).then(|| Value::Int(low, high, not.filter(|n| low < *n && *n < high)))
    }

    fn join(self, other: Value) -> Value {
        match (self, other) {
            (a, b) if a == b => a,
            (Value::Bool(p) | Value::Tested(p), Value::Bool(q) | Value::Tested(q)) if p == q => Value::Tested(p),
            (Value::Null | Value::Maybe, _) | (_, Value::Null | Value::Maybe) => Value::Maybe,
            (Value::Int(a, b, m), Value::Int(c, d, n)) => {
                let outside = |x: Option<i128>, low, high, not| x.filter(|x| *x < low || *x > high || not == Some(*x));
                Value::Int(a.min(c), b.max(d), outside(m, c, d, n).or(outside(n, a, b, m)))
            }
            _ => Value::Any,
        }
    }

    /// `Any` for everything that says nothing.
    fn plain(self) -> Value {
        match self {
            Value::Maybe => Value::Any,
            Value::Tested(b) => Value::Bool(b),
            v => v,
        }
    }
}

type State = Vec<Value>;
/// `None` where control never arrives.
type Reach = Option<State>;

fn join(a: Reach, b: Reach) -> Reach {
    match (a, b) {
        (Some(mut a), Some(b)) => {
            a.iter_mut().zip(b).for_each(|(x, y)| *x = x.join(y));
            Some(a)
        }
        (a, b) => a.or(b),
    }
}

/// A condition with one outcome.
pub struct Certain<'a> {
    pub node: Node<'a>,
    pub value: bool,
    /// Only the nullable annotations promise it.
    pub by_contract: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Fact {
    /// A member of something that may be `null`.
    NullDereference,
    /// `Value` of a nullable without one.
    EmptyNullable,
    AlwaysNull,
    /// `null` for a parameter that does not allow it.
    NullArgument,
    /// A value that may be `null` where `[DisallowNull]` forbids it.
    Disallowed,
    /// The result never fits its type.
    Overflow {
        checked: bool,
    },
    /// `Math.Sign` with only one possible result.
    Sign(i8),
    /// Outside of what `[ValueRange]` promises.
    OutOfRange,
}

#[derive(Default)]
pub struct Findings<'a> {
    pub conditions: Vec<Certain<'a>>,
    pub facts: Vec<(Fact, Node<'a>)>,
}

#[derive(Default, Clone, Copy)]
struct Outcomes {
    yes: bool,
    no: bool,
    contract: Option<bool>,
}

struct Walk<'a, 'b> {
    model: &'b Model<'a>,
    index: &'b FxHashMap<LocalRef<'a>, usize>,
    types: &'b [Ty<'a>],
    breaks: Vec<Reach>,
    continues: Vec<Reach>,
    record: bool,
    seen: FxHashMap<Node<'a>, Outcomes>,
    facts: FxHashSet<(Fact, Node<'a>)>,
    /// The compiler does not track `null` here.
    unannotated: bool,
    /// Attributes of the method whose results are looked at.
    promised: &'b [crate::semantic::symbol::Attr<'a>],
    /// Generic variables that have been used in a way that a missing value does not survive.
    used: FxHashSet<usize>,
    /// Where the function ends, with the state it ends in.
    exits: Vec<(Node<'a>, State)>,
}

/// Locals whose every access is visible in the function that declares them.
fn followed<'a>(model: &Model<'a>) -> FxHashMap<LocalRef<'a>, Node<'a>> {
    let mut owners: FxHashMap<LocalRef<'a>, Node<'a>> = FxHashMap::default();
    for l in model.locals() {
        let plain = !matches!(l.kind, LocalKind::Const | LocalKind::Range | LocalKind::Value | LocalKind::BackingField | LocalKind::Fixed);
        if plain && !l.flags.any(Flags::REF | Flags::OUT | Flags::IN) {
            if let Some(owner) = l.function().filter(|o| !o.kind().is_type_declaration()) {
                owners.insert(l, owner);
            }
        }
    }
    for (n, info) in model.nodes() {
        let Sym::Local(l) = info.sym else { continue };
        if !n.is(Kind::Identifier) {
            continue;
        }
        let home = n
            .ancestors()
            .find(|a| a.kind().is_function_boundary() || a.is(Kind::AccessorDeclaration) || a.kind().is_member_declaration() || a.is(Kind::GlobalStatement));
        let aliased = n.outer_paren().parent().is_some_and(|p| match p.kind() {
            Kind::RefExpression => true,
            Kind::PrefixUnaryExpression => p.op() == "&",
            Kind::Argument => p.has_modifier("ref") || p.has_modifier("in"),
            _ => false,
        });
        if aliased || home != owners.get(&l).copied() {
            owners.remove(&l);
        }
    }
    owners
}

pub fn analyze<'a>(model: &Model<'a>, root: Node<'a>) -> Findings<'a> {
    let mut functions: FxHashMap<Node<'a>, Vec<LocalRef<'a>>> = FxHashMap::default();
    for (l, owner) in followed(model) {
        functions.entry(owner).or_default().push(l);
    }
    let mut out = Vec::new();
    let mut facts = Vec::new();
    for function in root.walk() {
        let kind = function.kind();
        if !(kind.is_function_boundary() || kind.is_member_declaration() || kind == Kind::AccessorDeclaration) || kind.is_type_declaration() {
            continue;
        }
        let Some(body) = function.body().or_else(|| function.find(Kind::ArrowExpressionClause)) else { continue };
        if body.walk_same_function().any(|n| n.has_error()) {
            continue;
        }
        let mut locals = functions.remove(&function).unwrap_or_default();
        locals.sort_by_key(|l| l.decl.id());
        let index = locals.iter().enumerate().map(|(i, l)| (*l, i)).collect();
        let types: Vec<Ty<'a>> = locals.iter().map(|l| l.ty).collect();
        let mut walk = Walk {
            model,
            index: &index,
            types: &types,
            breaks: vec![],
            continues: vec![],
            record: true,
            seen: FxHashMap::default(),
            facts: FxHashSet::default(),
            unannotated: !model.nullable_at(body).warnings,
            promised: Some(function).filter(|f| f.is(Kind::MethodDeclaration)).and_then(|f| model.member_at(f)).map_or(&[], |m| m.attributes()),
            used: FxHashSet::default(),
            exits: vec![],
        };
        let start = locals.iter().map(|l| annotated(model, function, l)).collect();
        walk.visit(body, Some(start));
        let refused: Vec<Node<'a>> = walk.facts.iter().filter(|(f, _)| *f == Fact::NullArgument).map(|(_, n)| *n).collect();
        facts.extend(walk.facts.into_iter().filter(|(f, n)| *f != Fact::AlwaysNull || !refused.contains(n)));
        out.extend(walk.seen.into_iter().filter_map(|(node, o)| match (o.yes, o.no, o.contract) {
            (true, false, _) => Some(Certain { node, value: true, by_contract: false }),
            (false, true, _) => Some(Certain { node, value: false, by_contract: false }),
            (_, _, Some(value)) => Some(Certain { node, value, by_contract: true }),
            _ => None,
        }));
    }
    out.sort_by_key(|c| c.node.id());
    // A part that decides the whole says enough.
    let nodes: FxHashSet<Node<'a>> = out.iter().map(|c| c.node).collect();
    out.retain(|c| !is_composite(c.node) || !nodes.iter().any(|n| *n != c.node && c.node.contains(*n)));
    facts.sort_by_key(|(_, n)| n.id());
    Findings { conditions: out, facts }
}

/// Places where a function ends with `null` in `target` although `source` is not `null`.
pub fn unset_outputs<'a>(model: &Model<'a>, function: Node<'a>, source: LocalRef<'a>, target: LocalRef<'a>) -> Vec<Node<'a>> {
    let Some(body) = function.body().or_else(|| function.find(Kind::ArrowExpressionClause)) else { return Vec::new() };
    if body.walk_same_function().any(|n| n.has_error() || n.is(Kind::GotoStatement)) {
        return Vec::new();
    }
    let mut locals: Vec<LocalRef<'a>> = followed(model).into_iter().filter(|(_, owner)| *owner == function).map(|(l, _)| l).collect();
    locals.retain(|l| *l != source && *l != target);
    locals.extend([source, target]);
    let index: FxHashMap<LocalRef<'a>, usize> = locals.iter().enumerate().map(|(i, l)| (*l, i)).collect();
    let types: Vec<Ty<'a>> = locals.iter().map(|l| l.ty).collect();
    let (from, to) = (index[&source], index[&target]);
    let mut walk = Walk {
        model,
        index: &index,
        types: &types,
        breaks: vec![],
        continues: vec![],
        record: true,
        seen: FxHashMap::default(),
        facts: FxHashSet::default(),
        unannotated: false,
        promised: &[],
        used: FxHashSet::default(),
        exits: vec![],
    };
    let starts = |l: &LocalRef<'a>| match l.ty.ann {
        _ if l.flags.has(Flags::OUT) => Value::Any,
        Ann::Nullable if l.is_parameter() => Value::Maybe,
        Ann::NotNull if l.is_parameter() && l.ty.is_reference_type() => Value::NotNull,
        _ if l.is_parameter() && l.ty.nullable_underlying().is_some() => Value::Maybe,
        _ if l.is_parameter() && l.ty.is_value_type() => Value::NotNull,
        _ => initial(l.ty),
    };
    if let Some(end) = walk.visit(body, Some(locals.iter().map(starts).collect())) {
        let last = body.last_leaf();
        walk.exits.push((if body.is(Kind::Block) { last } else { last.next_leaf().unwrap_or(last) }, end));
    }
    let wrong = |s: &State| s[from] == Value::NotNull && matches!(s[to], Value::Null | Value::Maybe);
    walk.exits.into_iter().filter(|(_, s)| wrong(s)).map(|(n, _)| n).collect()
}

/// `[AllowNull] T value`
fn allows_null<'a>(l: LocalRef<'a>) -> bool {
    l.is_parameter()
        && l.decl.find_all(Kind::AttributeList).any(|a| a.find_all(Kind::Attribute).any(|a| a.name().is_some_and(|n| n.text().contains("AllowNull"))))
}

fn is_composite<'a>(node: Node<'a>) -> bool {
    node.is(Kind::PrefixUnaryExpression) || node.is(Kind::BinaryExpression) && matches!(node.op(), "&&" | "||")
}

/// `if (x == null) throw …;` protects against callers that ignore the annotations.
fn is_guard<'a>(node: Node<'a>) -> bool {
    let Some(branch) = node.ancestors().find(|a| a.kind().is_statement() || a.kind().is_function_boundary()) else { return false };
    let inside = branch.is(Kind::IfStatement) && branch.condition().is_some_and(|c| c.contains(node));
    let then = branch.child(Field::Consequence).and_then(|c| if c.is(Kind::Block) { c.first_named() } else { Some(c) });
    inside && then.is_some_and(|s| s.is(Kind::ThrowStatement))
}

/// The value goes somewhere, rather than being tested, replaced or dereferenced.
fn is_plain_use<'a>(node: Node<'a>) -> bool {
    let node = node.outer_paren();
    node.parent().is_some_and(|p| match p.kind() {
        Kind::BinaryExpression => p.op() == "+",
        Kind::AssignmentExpression => p.right() == Some(node),
        Kind::Argument | Kind::VariableDeclarator | Kind::ReturnStatement | Kind::ArrowExpressionClause => true,
        _ => false,
    })
}

/// The value a variable starts with; a parameter may promise a range.
fn annotated<'a>(model: &Model<'a>, function: Node<'a>, l: LocalRef<'a>) -> Value {
    let whole = initial(l.ty);
    let Value::Int(low, high, _) = whole else { return whole };
    let param = model.member_at(function).filter(|_| l.is_parameter()).and_then(|m| m.params.iter().find(|p| p.decl == Some(l.decl)));
    let ranges = param.map(|p| promised_ranges(p.attributes)).unwrap_or_default();
    let from = ranges.iter().map(|r| r.0).min().unwrap_or(low);
    let to = ranges.iter().map(|r| r.1).max().unwrap_or(high);
    Value::int(low.max(from), high.min(to), None).unwrap_or(whole)
}

/// What every value of the type has in common.
fn initial<'a>(ty: Ty<'a>) -> Value {
    let (low, high) = match ty.special() {
        Special::SByte => (i128::from(i8::MIN), i128::from(i8::MAX)),
        Special::Byte => (0, i128::from(u8::MAX)),
        Special::Int16 => (i128::from(i16::MIN), i128::from(i16::MAX)),
        Special::UInt16 => (0, i128::from(u16::MAX)),
        Special::Int32 => (i128::from(i32::MIN), i128::from(i32::MAX)),
        Special::UInt32 => (0, i128::from(u32::MAX)),
        Special::Int64 => (i128::from(i64::MIN), i128::from(i64::MAX)),
        Special::UInt64 => (0, i128::from(u64::MAX)),
        _ if ty.def().is_some_and(|d| d.kind == TypeKind::Enum) => (i128::from(i64::MIN), i128::from(u64::MAX)),
        _ => return Value::Any,
    };
    Value::Int(low, high, None)
}

/// What an unknown expression of the type evaluates to.
fn of_type<'a>(ty: Ty<'a>) -> Value {
    let present = ty.def().is_some_and(|d| matches!(d.kind, TypeKind::Struct | TypeKind::Enum)) && ty.nullable_underlying().is_none();
    match initial(ty) {
        Value::Any if present && !ty.is_bool() => Value::NotNull,
        v => v,
    }
}

/// The value after a conversion to the type.
fn fit<'a>(value: Value, ty: Ty<'a>) -> Value {
    match (value, initial(ty)) {
        (Value::Int(a, b, _), Value::Int(low, high, _)) if low <= a && b <= high => value,
        (_, range @ Value::Int(..)) => range,
        (Value::Bool(_) | Value::Tested(_), _) if ty.is_bool() => value,
        (Value::Null | Value::NotNull | Value::Maybe, _) if ty.is_reference_type() || ty.is_type_param() || ty.nullable_underlying().is_some() => value,
        // A number in a `long?` or an `object` is there.
        (Value::Int(..) | Value::Bool(_) | Value::Tested(_), _) if ty.is_reference_type() || ty.nullable_underlying().is_some() => Value::NotNull,
        _ => Value::Any,
    }
}

/// No value of the range is one of the type.
fn outside<'a>(value: Value, ty: Ty<'a>) -> bool {
    matches!((value, initial(ty)), (Value::Int(a, b, _), Value::Int(low, high, _)) if b < low || a > high)
}

/// Keeps a result known to have overflowed, so that what follows from it is not taken for granted.
fn store<'a>(value: Value, ty: Ty<'a>) -> Value {
    let wide = matches!(ty.special(), Special::Int32 | Special::UInt32 | Special::Int64 | Special::UInt64);
    if wide && outside(value, ty) { value } else { fit(value, ty) }
}

/// The two sides after `a < b`, where `b` may be equal unless `strict`.
fn below(a: Value, b: Value, strict: bool) -> Option<(Value, Value)> {
    let (Value::Int(a1, a2, an), Value::Int(b1, b2, bn)) = (a, b) else { return Some((a, b)) };
    let gap = i128::from(strict);
    Some((Value::int(a1, a2.min(b2 - gap), an)?, Value::int(b1.max(a1 + gap), b2, bn)?))
}

fn equal(a: Value, b: Value) -> Option<(Value, Value)> {
    match (a.plain(), b.plain()) {
        (Value::Int(a1, a2, an), Value::Int(b1, b2, bn)) => {
            let (low, high) = (a1.max(b1), a2.min(b2));
            let both = Value::int(low, high, an.or(bn))?;
            (low != high || an != Some(low) && bn != Some(low)).then_some((both, both))
        }
        (Value::Bool(x), Value::Bool(y)) => (x == y).then_some((a, b)),
        (Value::Null, Value::NotNull) | (Value::NotNull, Value::Null) => None,
        (Value::Null, Value::Any) | (Value::Any, Value::Null) => Some((Value::Null, Value::Null)),
        (Value::NotNull, Value::Any) | (Value::Any, Value::NotNull) => Some((Value::NotNull, Value::NotNull)),
        _ => Some((a, b)),
    }
}

fn different(a: Value, b: Value) -> Option<(Value, Value)> {
    let without = |x: Value, y: Value| match (x.plain(), y.plain()) {
        (Value::Int(low, high, not), Value::Int(c, d, _)) if c == d => {
            if low <= c && c <= high {
                Value::int(low, high, if c == low || c == high { Some(c) } else { not.or(Some(c)) })
            } else {
                Some(x)
            }
        }
        (Value::Null, Value::Null) => None,
        (Value::Any, Value::Null) => Some(Value::NotNull),
        (Value::Bool(p), Value::Bool(q)) if p == q => None,
        _ => Some(x),
    };
    Some((without(a, b)?, without(b, a)?))
}

impl<'a, 'b> Walk<'a, 'b> {
    fn slot(&self, node: Node<'a>) -> Option<usize> {
        let mut node = node.unparen();
        while let Some(e) = Some(node).filter(|n| n.is(Kind::PostfixUnaryExpression) && n.op() == "!").and_then(Node::expr) {
            node = e.unparen();
        }
        match self.model.sym(node) {
            Sym::Local(l) if node.is(Kind::Identifier) => self.index.get(&l).copied(),
            _ => None,
        }
    }

    fn declared(&self, node: Node<'a>) -> Option<usize> {
        self.model.declared(node).and_then(|l| self.index.get(&l).copied())
    }

    /// Records the narrowed value of an operand, when it is a variable or an assignment to one.
    fn narrow(&self, node: Node<'a>, value: Value, state: &mut State) {
        let node = node.unparen();
        let target = if node.is(Kind::AssignmentExpression) { node.left() } else { Some(node) };
        if let Some(i) = target.and_then(|t| self.slot(t)) {
            state[i] = fit(value, self.types[i]);
        }
    }

    /// Repeating what an enclosing condition established is often deliberate.
    fn uses_tested(&self, node: Node<'a>, state: &State) -> bool {
        node.walk().any(|n| n.is(Kind::Identifier) && self.slot(n).is_some_and(|i| matches!(state[i], Value::Tested(_))))
    }

    fn check_range(&mut self, value: Value, attributes: &[crate::semantic::symbol::Attr<'a>], node: Node<'a>) {
        if let Value::Int(low, high, _) = value {
            let ranges = promised_ranges(attributes);
            if !ranges.is_empty() && !ranges.iter().any(|(a, b)| *a <= high && low <= *b) {
                self.fact(Fact::OutOfRange, node);
            }
        }
    }

    fn fact(&mut self, fact: Fact, node: Node<'a>) {
        if self.record {
            self.facts.insert((fact, node.unparen()));
        }
    }

    /// The result of an operator, which is noted when it cannot fit the type.
    fn compute(&mut self, node: Node<'a>, op: &str, a: Value, b: Value, ty: Ty<'a>) -> Value {
        let Some(result) = arithmetic(op, a, b) else { return initial(ty) };
        let integral = matches!(ty.special(), Special::Int16 | Special::SByte | Special::Int32 | Special::UInt32 | Special::Int64 | Special::UInt64);
        if !integral || !outside(result, ty) {
            return fit(result, ty);
        }
        // Only one operand may be anything, and an overflow inside an operand is enough.
        let known = [(a, node.left().or_else(|| node.expr())), (b, node.right())]
            .into_iter()
            .all(|(v, e)| v != initial(ty) && e.is_none_or(|e| e.unparen().is(Kind::Identifier) || self.model.constant(e).is_some()));
        if !known {
            return initial(ty);
        }
        let context = node.ancestors().find(|a| a.is_any(&[Kind::CheckedExpression, Kind::CheckedStatement]));
        match context.map(|c| c.first_leaf().text()) {
            Some("unchecked") => {}
            context => self.fact(Fact::Overflow { checked: context.is_some() }, node),
        }
        result
    }

    fn note(&mut self, node: Node<'a>, yes: bool, no: bool, contract: Option<bool>) {
        if self.record && self.model.constant(node).is_none() {
            let o = self.seen.entry(node).or_default();
            o.yes |= yes;
            o.no |= no;
            o.contract = contract;
        }
    }

    fn sequence(&mut self, nodes: impl IntoIterator<Item = Node<'a>>, state: Reach) -> Reach {
        nodes.into_iter().fold(state, |s, n| self.visit(n, s))
    }

    fn opt(&mut self, node: Option<Node<'a>>, state: Reach) -> Reach {
        match node {
            Some(n) => self.visit(n, state),
            None => state,
        }
    }

    fn visit(&mut self, node: Node<'a>, state: Reach) -> Reach {
        let mut state = state?;
        if node.kind().is_statement() {
            return self.statement(node, state);
        }
        if node.is(Kind::ArrowExpressionClause) {
            return node.expr().or_else(|| node.first_named()).and_then(|e| self.result(e, state));
        }
        let (_, reaches) = self.eval(node, &mut state);
        reaches.then_some(state)
    }

    /// A value the function returns.
    fn result(&mut self, e: Node<'a>, mut state: State) -> Reach {
        let (value, reaches) = self.eval(e, &mut state);
        self.check_range(value, self.promised, e);
        reaches.then_some(state)
    }

    /// Splits on a condition, reporting a lone variable as well.
    fn test(&mut self, condition: Option<Node<'a>>, state: State) -> (Reach, Reach) {
        let Some(c) = condition else { return (Some(state), None) };
        let tested = self.uses_tested(c, &state);
        let (yes, no) = self.condition(c, state);
        if !tested && c.unparen().is(Kind::Identifier) && (yes.is_some() || no.is_some()) {
            self.note(c.unparen(), yes.is_some(), no.is_some(), None);
        }
        (yes, no)
    }

    /// Runs a loop until its head no longer changes, then once more to record.
    fn repeat(&mut self, entry: State, mut turn: impl FnMut(&mut Self, State) -> (Reach, Reach)) -> Reach {
        let record = std::mem::replace(&mut self.record, false);
        let mut head = entry;
        for round in 0.. {
            self.breaks.push(None);
            self.continues.push(None);
            let (back, _) = turn(self, head.clone());
            self.breaks.pop();
            self.continues.pop();
            let Some(next) = join(Some(head.clone()), back).filter(|n| *n != head) else { break };
            if round < 2 {
                head = next;
            } else {
                for (i, (h, n)) in head.iter_mut().zip(next).enumerate() {
                    // Every step goes further up, so that this ends: the whole type, then anything, then maybe null.
                    if *h != n {
                        let whole = initial(self.types[i]);
                        *h = match n {
                            Value::Maybe => Value::Maybe,
                            _ if *h == whole => Value::Any,
                            _ => whole,
                        };
                    }
                }
            }
        }
        self.record = record;
        self.breaks.push(None);
        self.continues.push(None);
        let (_, exit) = turn(self, head);
        self.continues.pop();
        let breaks = self.breaks.pop().flatten();
        join(exit, breaks)
    }

    fn take_continues(&mut self, state: Reach) -> Reach {
        let pending = self.continues.last_mut().and_then(Option::take);
        join(state, pending)
    }

    fn statement(&mut self, node: Node<'a>, state: State) -> Reach {
        match node.kind() {
            Kind::LocalFunctionStatement | Kind::EmptyStatement => Some(state),
            Kind::IfStatement => {
                let (yes, no) = self.test(node.condition(), state);
                let then = self.opt(node.child(Field::Consequence), yes);
                let other = self.opt(node.child(Field::Alternative).and_then(Node::body), no);
                join(then, other)
            }
            Kind::WhileStatement => self.repeat(state, |me, s| {
                let (yes, no) = me.test(node.condition(), s);
                let end = me.opt(node.body(), yes);
                (me.take_continues(end), no)
            }),
            Kind::DoStatement => self.repeat(state, |me, s| {
                let end = me.opt(node.body(), Some(s));
                match me.take_continues(end) {
                    Some(end) => me.test(node.condition(), end),
                    None => (None, None),
                }
            }),
            Kind::ForStatement => {
                let setup: Vec<Node<'a>> = node.named().filter(|c| !matches!(c.field(), Field::Update | Field::Condition | Field::Body)).collect();
                let updates: Vec<Node<'a>> = node.children().filter(|c| c.field() == Field::Update).collect();
                let entry = self.sequence(setup, Some(state))?;
                self.repeat(entry, |me, s| {
                    let (yes, no) = me.test(node.condition(), s);
                    let end = me.opt(node.body(), yes);
                    let end = me.take_continues(end);
                    (me.sequence(updates.iter().copied(), end), no)
                })
            }
            Kind::ForeachStatement => {
                let entry = self.opt(node.expr(), Some(state))?;
                let own: Vec<usize> = self.index.iter().filter(|(l, _)| l.kind != LocalKind::Parameter && node.contains(l.decl)).map(|(_, i)| *i).collect();
                self.repeat(entry, |me, s| {
                    let mut inside = s.clone();
                    for &i in &own {
                        inside[i] = initial(me.types[i]);
                    }
                    let end = me.opt(node.body(), Some(inside));
                    (me.take_continues(end), Some(s))
                })
            }
            Kind::SwitchStatement => {
                let governing = node.condition().or_else(|| node.expr());
                let mut state = self.opt(governing, Some(state))?;
                let sections: Vec<Node<'a>> =
                    node.descendants().filter(|n| n.is(Kind::SwitchSection) && n.ancestor(Kind::SwitchStatement) == Some(node)).collect();
                let subject = governing.and_then(|g| self.slot(g)).filter(|_| !node.walk().any(|n| n.is(Kind::GotoStatement)));
                let mut rest = subject.map(|i| state[i]);
                let mut entries: Vec<Option<Value>> = Vec::new();
                for section in &sections {
                    let mut entry: Option<Value> = None;
                    for label in section.find_all(Kind::CaseLabel) {
                        let (Some(i), Some(value), Some(p)) = (subject, rest, label.child(Field::Pattern)) else { continue };
                        let (yes, no) = self.pattern(p, value, self.types[i]);
                        entry = entry.map_or(yes, |e| Some(yes.map_or(e, |y| e.join(y))));
                        if label.child(Field::Pattern) == label.named().last() {
                            rest = no.or(rest);
                        }
                    }
                    entries.push(entry);
                }
                self.breaks.push(None);
                let mut default = false;
                for (section, value) in sections.into_iter().zip(entries) {
                    let mut entry = state.clone();
                    for (l, i) in self.index.iter().filter(|(l, _)| node.contains(l.decl)) {
                        entry[*i] = initial(l.ty);
                    }
                    let fallback = section.has(Kind::DefaultLabel);
                    default |= fallback;
                    if let Some(i) = subject {
                        entry[i] = match (fallback, value, rest) {
                            (false, Some(v), _) => v,
                            (true, None, Some(r)) => r,
                            (true, Some(v), Some(r)) => v.join(r),
                            _ => state[i],
                        };
                    }
                    let _ = self.sequence(section.named().filter(|n| n.kind().is_statement()), Some(entry));
                }
                let breaks = self.breaks.pop().flatten();
                if let (Some(i), Some(r)) = (subject, rest) {
                    state[i] = r;
                }
                join(breaks, (!default).then_some(state))
            }
            // Any jump may arrive at a label with any state.
            Kind::LabeledStatement => {
                let anything = self.types.iter().map(|t| initial(*t)).collect();
                self.opt(node.body(), Some(anything))
            }
            Kind::GotoStatement => None,
            Kind::BreakStatement => {
                if let Some(b) = self.breaks.last_mut() {
                    *b = join(b.take(), Some(state));
                }
                None
            }
            Kind::ContinueStatement => {
                if let Some(c) = self.continues.last_mut() {
                    *c = join(c.take(), Some(state));
                }
                None
            }
            Kind::ReturnStatement => {
                let end = match node.expr() {
                    Some(e) => self.result(e, state),
                    None => Some(state),
                };
                if let Some(end) = end.filter(|_| self.record) {
                    self.exits.push((node, end));
                }
                None
            }
            Kind::ThrowStatement => {
                self.opt(node.expr(), Some(state));
                None
            }
            Kind::YieldStatement if node.has(Kind::KwBreak) => None,
            Kind::TryStatement => self.try_statement(node, state),
            _ => self.sequence(node.named(), Some(state)),
        }
    }

    fn try_statement(&mut self, node: Node<'a>, state: State) -> Reach {
        // An exception may arrive after any of the writes.
        let mut thrown = state.clone();
        self.forget(node, &mut thrown, false);
        let mut exit = self.opt(node.body().or_else(|| node.find(Kind::Block)), Some(state));
        for c in node.find_all(Kind::CatchClause) {
            let end = self.sequence(c.named().filter(|n| !n.is(Kind::CatchDeclaration)), Some(thrown.clone()));
            exit = join(exit, end);
        }
        let Some(finally) = node.find(Kind::FinallyClause) else { return exit };
        let block = finally.body().or_else(|| finally.find(Kind::Block));
        self.opt(block, Some(thrown));
        let record = std::mem::replace(&mut self.record, false);
        let exit = self.opt(block, exit);
        self.record = record;
        exit
    }

    /// Resets the variables written or, if asked, declared inside the node.
    fn forget(&self, node: Node<'a>, state: &mut State, declared: bool) {
        for n in node.walk_same_function() {
            let write = match n.kind() {
                Kind::AssignmentExpression => n.left(),
                Kind::PrefixUnaryExpression | Kind::PostfixUnaryExpression if matches!(n.op(), "++" | "--") => n.expr(),
                Kind::Argument if n.has_modifier("out") => n.expr(),
                _ => None,
            };
            let parts =
                write.into_iter().flat_map(|w| if w.is(Kind::TupleExpression) { w.find_all(Kind::Argument).filter_map(Node::expr).collect() } else { vec![w] });
            for i in parts.filter_map(|w| self.slot(w)) {
                state[i] = initial(self.types[i]);
            }
        }
        if declared {
            for (l, i) in self.index.iter().filter(|(l, _)| node.contains(l.decl)) {
                state[*i] = initial(l.ty);
            }
        }
    }

    /// The operator is the one the language defines.
    fn built_in(&self, node: Node<'a>) -> bool {
        self.model
            .member(node)
            .is_none_or(|m| m.container.namespace == "System" && matches!(m.container.name, "String" | "Delegate" | "MulticastDelegate" | "Object"))
    }

    /// A first check of the same field shows that the annotation is not relied on.
    fn tested_before(&self, node: Node<'a>) -> bool {
        let node = node.unparen();
        let variable = self.slot(node).is_some();
        let Some(function) = node.ancestors().find(|a| a.kind().is_function_boundary() || a.kind().is_member_declaration()) else { return false };
        function.walk_same_function().take_while(|n| n.start() < node.start()).any(|n| {
            let operand = match n.kind() {
                Kind::ConditionalAccessExpression => n.expr(),
                Kind::IsExpression if n.ty().is_some_and(|t| t.text() == "object") => n.expr().or_else(|| n.left()),
                // The state of a variable already knows about these.
                _ if variable => None,
                Kind::IsPatternExpression => n.expr(),
                Kind::BinaryExpression if matches!(n.op(), "==" | "!=") && n.right().is_some_and(|r| r.text() == "null") => n.left(),
                _ => None,
            };
            operand.is_some_and(|o| o.start() < node.start() && o.unparen().same_code(node))
        })
    }

    fn promised(&self, node: Node<'a>) -> bool {
        if self.model.member(node).is_some_and(|m| m.kind == MemberKind::Field && m.container.is_value_type() && !m.is_static()) {
            // A default struct can have null in any reference field, whatever its annotation says.
            return false;
        }
        let ty = self.model.ty(node);
        if let TyKind::Param(p) = ty.kind {
            return self.model.nullable_at(node).annotations && ty.ann != Ann::Nullable && p.constraints().class && !p.constraints().class_nullable;
        }
        ty.is_known() && ty.is_reference_type() && !ty.is_type_param() && ty.ann == Ann::NotNull
    }

    /// The states in which the condition holds and does not.
    fn condition(&mut self, node: Node<'a>, mut state: State) -> (Reach, Reach) {
        let node = node.unparen();
        match node.kind() {
            Kind::PrefixUnaryExpression if node.op() == "!" && self.built_in(node) => {
                let Some(e) = node.expr() else { return (Some(state.clone()), Some(state)) };
                let (yes, no) = self.condition(e, state);
                if yes.is_some() || no.is_some() {
                    self.note(node, no.is_some(), yes.is_some(), None);
                }
                (no, yes)
            }
            Kind::BinaryExpression if matches!(node.op(), "&&" | "||") && self.built_in(node) => {
                let (Some(l), Some(r)) = (node.left(), node.right()) else { return (Some(state.clone()), Some(state)) };
                let and = node.op() == "&&";
                let tested = self.uses_tested(node, &state);
                let (yes, no) = self.condition(l, state);
                let (go, stop) = if and { (yes, no) } else { (no, yes) };
                let (yes, no) = match go {
                    Some(s) => self.condition(r, s),
                    None => (None, None),
                };
                let (yes, no) = if and { (yes, join(stop, no)) } else { (join(stop, yes), no) };
                if !tested && (yes.is_some() || no.is_some()) {
                    self.note(node, yes.is_some(), no.is_some(), None);
                }
                (yes, no)
            }
            Kind::MemberAccessExpression
                if node.name().is_some_and(|n| n.text() == "HasValue") && node.expr().is_some_and(|e| self.model.ty(e).nullable_underlying().is_some()) =>
            {
                let Some(e) = node.expr() else { return (Some(state.clone()), Some(state)) };
                let (value, reaches) = self.eval(e, &mut state);
                if !reaches {
                    return (None, None);
                }
                let (yes, no) = (different(value, Value::Null), equal(value, Value::Null));
                // The negation around it is reported as a whole.
                if !node.outer_paren().parent().is_some_and(|p| p.is(Kind::PrefixUnaryExpression)) {
                    self.note(node, yes.is_some(), no.is_some(), None);
                }
                let side = |v: Option<(Value, Value)>| {
                    v.map(|(v, _)| {
                        let mut s = state.clone();
                        self.narrow(e, v, &mut s);
                        s
                    })
                };
                (side(yes), side(no))
            }
            Kind::BinaryExpression if matches!(node.op(), "==" | "!=" | "<" | "<=" | ">" | ">=") => self.comparison(node, state),
            Kind::IsPatternExpression | Kind::IsExpression => {
                let Some(e) = node.expr().or_else(|| node.left()) else { return (Some(state.clone()), Some(state)) };
                let (value, reaches) = self.eval(e, &mut state);
                if !reaches {
                    return (None, None);
                }
                let ty = self.model.ty(e);
                let (yes, no, contract) = match node.child(Field::Pattern) {
                    Some(p) => {
                        let (yes, no) = self.pattern(p, value, ty);
                        let promised = value == Value::Any && self.promised(e);
                        let certain = match (promised, p.unparen().text().trim()) {
                            (true, "null") => Some(false),
                            (true, "not null" | "{ }" | "{}") => Some(true),
                            _ => None,
                        };
                        (yes, no, certain)
                    }
                    None => ((value != Value::Null).then_some(if value.plain() == Value::Any { Value::NotNull } else { value }), Some(value), None),
                };
                let introduces = node.child(Field::Pattern).is_some_and(|p| p.is_any(&[Kind::VarPattern, Kind::DiscardPattern]));
                if !introduces && !is_guard(node) {
                    self.note(node, yes.is_some(), no.is_some(), contract.filter(|_| !self.tested_before(e)));
                }
                let side = |me: &Self, v: Option<Value>, matched: bool| {
                    v.map(|v| {
                        let mut s = state.clone();
                        me.narrow(e, v, &mut s);
                        for d in node.walk() {
                            if let Some(i) = me.declared(d) {
                                let known = matched && d.is_any(&[Kind::DeclarationPattern, Kind::RecursivePattern]) && me.types[i].is_reference_type();
                                s[i] = if known { Value::NotNull } else { initial(me.types[i]) };
                            }
                        }
                        s
                    })
                };
                (side(self, yes, true), side(self, no, false))
            }
            _ => {
                let (value, reaches) = self.eval(node, &mut state);
                if !reaches {
                    return (None, None);
                }
                let (mut yes, mut no) = (state.clone(), state);
                if !matches!(value, Value::Bool(_) | Value::Tested(_)) {
                    self.narrow(node, Value::Tested(true), &mut yes);
                    self.narrow(node, Value::Tested(false), &mut no);
                }
                let value = value.plain();
                ((value != Value::Bool(false)).then_some(yes), (value != Value::Bool(true)).then_some(no))
            }
        }
    }

    fn comparison(&mut self, node: Node<'a>, mut state: State) -> (Reach, Reach) {
        let (Some(l), Some(r)) = (node.left(), node.right()) else { return (Some(state.clone()), Some(state)) };
        let (a, reaches) = self.eval(l, &mut state);
        if !reaches {
            return (None, None);
        }
        let (b, reaches) = self.eval(r, &mut state);
        if !reaches {
            return (None, None);
        }
        // `r` may have changed what `l` read.
        let a = self.slot(l).map_or(a, |i| state[i]);
        let sane = |v: Value, e: Node<'a>| if outside(v, self.model.ty(e)) { initial(self.model.ty(e)) } else { v };
        let (a, b) = (sane(a, l), sane(b, r));
        let lifted =
            matches!((a, b), (Value::Null, Value::NotNull) | (Value::NotNull, Value::Null)) && [l, r].iter().any(|e| self.model.ty(*e).is_value_type());
        let custom = !self.built_in(node) && !lifted;
        let nullness = a == Value::Null || b == Value::Null;
        // An overloaded operator is still expected to treat `null` as `null`.
        if custom && !nullness {
            return (Some(state.clone()), Some(state));
        }
        let (yes, no) = match node.op() {
            "==" => (equal(a, b), different(a, b)),
            "!=" => (different(a, b), equal(a, b)),
            "<" => (below(a, b, true), below(b, a, false).map(|(b, a)| (a, b))),
            "<=" => (below(a, b, false), below(b, a, true).map(|(b, a)| (a, b))),
            ">" => (below(b, a, true).map(|(b, a)| (a, b)), below(a, b, false)),
            _ => (below(b, a, false).map(|(b, a)| (a, b)), below(a, b, true)),
        };
        // `x < null` and floating point comparisons say nothing.
        let known = |v: Value| !matches!(v, Value::Any | Value::Maybe);
        let contract = match (a, b) {
            (Value::Any, Value::Null) if self.promised(l) => Some(node.op() == "!="),
            (Value::Null, Value::Any) if self.promised(r) => Some(node.op() == "!="),
            _ => None,
        };
        let (yes, no) = if known(a) && known(b) || contract.is_some() || matches!(node.op(), "==" | "!=") { (yes, no) } else { (Some((a, b)), Some((a, b))) };
        if !custom && (!nullness || !is_guard(node)) {
            let tested = if b == Value::Null { l } else { r };
            self.note(node, yes.is_some(), no.is_some(), contract.filter(|_| !self.tested_before(tested)));
        }
        let side = |v: Option<(Value, Value)>| {
            v.map(|(a, b)| {
                let mut s = state.clone();
                self.narrow(l, a, &mut s);
                self.narrow(r, b, &mut s);
                s
            })
        };
        (side(yes), side(no))
    }

    /// What the value may be when the pattern matches and when it does not.
    fn pattern(&mut self, node: Node<'a>, value: Value, ty: Ty<'a>) -> (Option<Value>, Option<Value>) {
        let present = || (value != Value::Null).then_some(if value.plain() == Value::Any { Value::NotNull } else { value });
        match node.kind() {
            Kind::ParenthesizedPattern => node.first_named().map_or((Some(value), Some(value)), |p| self.pattern(p, value, ty)),
            Kind::NegatedPattern => {
                let Some(p) = node.first_named() else { return (Some(value), Some(value)) };
                let (yes, no) = self.pattern(p, value, ty);
                (no, yes)
            }
            Kind::AndPattern | Kind::OrPattern => {
                let parts: Vec<Node<'a>> = node.named().collect();
                let [l, r] = parts[..] else { return (Some(value), Some(value)) };
                let and = node.is(Kind::AndPattern);
                let (yes, no) = self.pattern(l, value, ty);
                let (go, stop) = if and { (yes, no) } else { (no, yes) };
                let (yes, no) = go.map_or((None, None), |v| self.pattern(r, v, ty));
                let either = |a: Option<Value>, b: Option<Value>| match (a, b) {
                    (Some(a), Some(b)) => Some(a.join(b)),
                    (a, b) => a.or(b),
                };
                if and { (yes, either(stop, no)) } else { (either(stop, yes), no) }
            }
            Kind::VarPattern | Kind::DiscardPattern => (Some(value), None),
            Kind::ConstantPattern | Kind::RelationalPattern => {
                let Some(e) = node.expr().or_else(|| node.named().last()) else { return (Some(value), Some(value)) };
                let Some(constant) = self.model.constant(e).map(of_constant).filter(|c| *c != Value::Any && !ty.is(Special::Char)) else {
                    return (present(), Some(value));
                };
                if constant != Value::Null && ty.nullable_underlying().is_some() || matches!(constant, Value::Int(..)) && !matches!(value, Value::Int(..)) {
                    return (present(), Some(value));
                }
                let first = |v: Option<(Value, Value)>| v.map(|(a, _)| a);
                let second = |v: Option<(Value, Value)>| v.map(|(_, b)| b);
                if node.is(Kind::ConstantPattern) {
                    return (first(equal(value, constant)), first(different(value, constant)));
                }
                match node.first_leaf().text() {
                    "<" => (first(below(value, constant, true)), second(below(constant, value, false))),
                    "<=" => (first(below(value, constant, false)), second(below(constant, value, true))),
                    ">" => (second(below(constant, value, true)), first(below(value, constant, false))),
                    _ => (second(below(constant, value, false)), first(below(value, constant, true))),
                }
            }
            Kind::RecursivePattern if matches!(node.text().trim(), "{ }" | "{}") => {
                let no = match value {
                    Value::Null | Value::Any | Value::Maybe => Some(Value::Null),
                    _ => None,
                };
                (present(), no.filter(|_| !ty.is_value_type() || ty.nullable_underlying().is_some()))
            }
            _ => (present(), Some(value)),
        }
    }

    /// The value of an expression and whether evaluating it can finish.
    fn eval(&mut self, node: Node<'a>, state: &mut State) -> (Value, bool) {
        let node = node.unparen();
        let ty = self.model.ty(node);
        if let Some(c) = self.model.constant(node) {
            return (if ty.is(Special::Char) { Value::NotNull } else { of_constant(c) }, true);
        }
        let general = of_type;
        match node.kind() {
            Kind::LambdaExpression | Kind::AnonymousMethodExpression => return (Value::NotNull, true),
            Kind::Identifier if self.slot(node).is_some_and(|i| state[i] == Value::Null && self.types[i].is_reference_type()) => {
                if self.unannotated && is_plain_use(node) {
                    self.fact(Fact::AlwaysNull, node);
                }
                return (Value::Null, true);
            }
            Kind::Identifier => return (self.slot(node).map_or_else(|| general(ty), |i| if state[i] == Value::Any { general(ty) } else { state[i] }), true),
            Kind::This | Kind::TypeofExpression => return (Value::NotNull, true),
            Kind::ThrowExpression => {
                if let Some(e) = node.expr() {
                    self.eval(e, state);
                }
                return (Value::Any, false);
            }
            Kind::VariableDeclarator => {
                let value = node.child(Field::Value).map(|v| self.eval(v, state));
                if let Some(i) = self.declared(node) {
                    state[i] = value.map_or_else(|| initial(self.types[i]), |(v, _)| store(v, self.types[i]));
                }
                return (Value::Any, value.is_none_or(|v| v.1));
            }
            Kind::AssignmentExpression => return self.assignment(node, state),
            Kind::PrefixUnaryExpression | Kind::PostfixUnaryExpression if matches!(node.op(), "++" | "--") => {
                let Some(e) = node.expr() else { return (general(ty), true) };
                let (old, reaches) = self.eval(e, state);
                let step = Value::Int(1, 1, None);
                let new = if self.built_in(node) { self.compute(node, &node.op()[..1], old, step, ty) } else { Value::Any };
                if let Some(i) = self.slot(e) {
                    state[i] = if outside(new, self.types[i]) { new } else { fit(new, self.types[i]) };
                }
                return (if node.is(Kind::PostfixUnaryExpression) { old } else { new }, reaches);
            }
            Kind::PostfixUnaryExpression if node.op() == "!" => {
                let (value, reaches) = node.expr().map_or((Value::Any, true), |e| self.eval(e, state));
                return (if value == Value::Maybe { Value::NotNull } else { value }, reaches);
            }
            Kind::PrefixUnaryExpression if node.op() == "-" => {
                let (value, reaches) = node.expr().map_or((Value::Any, true), |e| self.eval(e, state));
                let zero = Value::Int(0, 0, None);
                return (if self.built_in(node) { self.compute(node, "-", zero, value, ty) } else { general(ty) }, reaches);
            }
            Kind::InvocationExpression => return self.call(node, state),
            Kind::CheckedExpression => return node.expr().map_or((of_type(ty), true), |e| self.eval(e, state)),
            Kind::PrefixUnaryExpression if node.op() == "!" => return self.boolean(node, state),
            Kind::IsPatternExpression | Kind::IsExpression => return self.boolean(node, state),
            Kind::MemberAccessExpression
                if node.name().is_some_and(|n| n.text() == "HasValue")
                    && ty.is_bool()
                    && node.expr().is_some_and(|e| self.model.ty(e).nullable_underlying().is_some()) =>
            {
                return self.boolean(node, state);
            }
            Kind::AsExpression => {
                let Some(e) = node.expr().or_else(|| node.left()) else { return (Value::Any, true) };
                let (value, reaches) = self.eval(e, state);
                return (if value == Value::Null { value } else { Value::Maybe }, reaches);
            }
            Kind::BinaryExpression => {
                let op = node.op();
                if matches!(op, "&&" | "||" | "==" | "!=" | "<" | "<=" | ">" | ">=") {
                    return self.boolean(node, state);
                }
                let (Some(l), Some(r)) = (node.left(), node.right()) else { return (general(ty), true) };
                let (a, reaches) = self.eval(l, state);
                if !reaches {
                    return (Value::Any, false);
                }
                if op == "??" {
                    let mut other = state.clone();
                    let (b, reaches) = self.eval(r, &mut other);
                    if !reaches {
                        self.narrow(l, Value::NotNull, state);
                        return (Value::NotNull, true);
                    }
                    *state = join(Some(std::mem::take(state)), Some(other)).unwrap_or_default();
                    let value = if a == Value::Null || b == Value::NotNull { b } else { Value::Any };
                    return (value, true);
                }
                let (b, reaches) = self.eval(r, state);
                let a = self.slot(l).map_or(a, |i| state[i]);
                let value = if ty.is(Special::String) {
                    Value::NotNull
                } else if self.built_in(node) {
                    match self.compute(node, op, a, b, ty) {
                        Value::Any => general(ty),
                        v => v,
                    }
                } else {
                    general(ty)
                };
                return (value, reaches);
            }
            Kind::ConditionalExpression => {
                let (yes, no) = self.test(node.condition(), std::mem::take(state));
                let mut value: Option<Value> = None;
                let mut end: Reach = None;
                for (branch, reach) in [(Field::Consequence, yes), (Field::Alternative, no)] {
                    if let (Some(e), Some(mut s)) = (node.child(branch), reach) {
                        let (v, reaches) = self.eval(e, &mut s);
                        if reaches {
                            value = Some(value.map_or(v, |x| x.join(v)));
                            end = join(end, Some(s));
                        }
                    }
                }
                let reaches = end.is_some();
                *state = end.unwrap_or_else(|| self.types.iter().map(|t| initial(*t)).collect());
                return (value.unwrap_or(Value::Any), reaches);
            }
            Kind::ConditionalAccessExpression => {
                let receiver = node.expr();
                if let Some(r) = receiver {
                    self.eval(r, state);
                }
                let mut inside = state.clone();
                for n in node.named().filter(|n| Some(*n) != receiver) {
                    self.eval(n, &mut inside);
                }
                *state = join(Some(std::mem::take(state)), Some(inside)).unwrap_or_default();
                if let Some(i) = receiver.and_then(|r| self.slot(r)).filter(|i| state[*i] == Value::Any) {
                    state[i] = Value::Maybe;
                }
                return (Value::Any, true);
            }
            Kind::SwitchExpression => {
                if let Some(e) = node.expr() {
                    self.eval(e, state);
                }
                let mut end: Reach = None;
                for arm in node.descendants().filter(|n| n.is(Kind::SwitchExpressionArm) && n.ancestor(Kind::SwitchExpression) == Some(node)) {
                    let mut s = state.clone();
                    self.forget(arm, &mut s, true);
                    let done = self.sequence(arm.named().filter(|n| !n.kind().is_pattern()), Some(s));
                    end = join(end, done);
                }
                let reaches = end.is_some();
                if let Some(end) = end {
                    *state = end;
                }
                return (general(ty), reaches);
            }
            Kind::CastExpression => {
                let (value, reaches) = node.expr().map_or((Value::Any, true), |e| self.eval(e, state));
                let kept = self.model.member(node).is_none();
                return (if kept { fit(value, ty) } else { general(ty) }, reaches);
            }
            Kind::QueryExpression => {
                self.forget(node, state, true);
                return (Value::NotNull, true);
            }
            Kind::MemberAccessExpression => {
                if let Some(e) = node.expr() {
                    let (value, reaches) = self.eval(e, state);
                    self.dereference(node, e, value, state);
                    return (general(ty), reaches);
                }
            }
            _ => {}
        }
        let mut reaches = true;
        let mut lone = Vec::new();
        for n in node.named() {
            if n.kind().is_statement() || n.kind().is_type() {
                continue;
            }
            if let Some(i) = Some(n).filter(|n| n.is(Kind::Argument) && n.has_modifier("out")).and_then(Node::expr).and_then(|e| self.slot(e)) {
                state[i] = initial(self.types[i]);
                continue;
            }
            let (value, done) = self.eval(n, state);
            reaches &= done;
            if let (true, Some(e), Value::Bool(b)) = (n.is(Kind::Argument), n.expr().map(Node::unparen), value) {
                lone.push((e, b));
            }
        }
        for (e, b) in lone.into_iter().filter(|(e, _)| e.is(Kind::Identifier)) {
            self.note(e, b, !b, None);
        }
        if let Some(i) = self.declared(node) {
            state[i] = initial(self.types[i]);
        }
        if node.is(Kind::ElementAccessExpression) {
            let indexer = self.model.member(node);
            for (i, a) in node.args().enumerate() {
                if let (Some(p), Some(e)) = (indexer.and_then(|m| m.param_for(i)).filter(|p| !p.attributes.is_empty()), a.expr()) {
                    let value = self.slot(e).map_or(Value::Any, |i| state[i]);
                    self.check_disallowed(value, p.ty, p.attributes, e);
                }
            }
            if let Some(e) = node.expr() {
                if self.unannotated && self.slot(e).is_some_and(|i| matches!(state[i], Value::Null | Value::Maybe)) {
                    self.fact(Fact::NullDereference, e);
                }
                self.narrow_reference(e, state);
            }
        }
        if node.is(Kind::Argument) {
            return (node.expr().and_then(|e| self.slot(e)).map_or(Value::Any, |i| state[i]), reaches);
        }
        let created = [
            Kind::ObjectCreationExpression,
            Kind::ImplicitObjectCreationExpression,
            Kind::ArrayCreationExpression,
            Kind::ImplicitArrayCreationExpression,
            Kind::AnonymousObjectCreationExpression,
            Kind::InterpolatedStringExpression,
            Kind::CollectionExpression,
            Kind::WithExpression,
        ];
        (if node.is_any(&created) && ty.nullable_underlying().is_none() { Value::NotNull } else { general(ty) }, reaches)
    }

    fn boolean(&mut self, node: Node<'a>, state: &mut State) -> (Value, bool) {
        let (yes, no) = self.condition(node, std::mem::take(state));
        let value = match (yes.is_some(), no.is_some()) {
            (true, false) => Value::Bool(true),
            (false, true) => Value::Bool(false),
            _ => Value::Any,
        };
        let end = join(yes, no);
        let reaches = end.is_some();
        *state = end.unwrap_or_else(|| self.types.iter().map(|t| initial(*t)).collect());
        (value, reaches)
    }

    /// Reading a member proves that the receiver exists.
    fn dereference(&mut self, access: Node<'a>, receiver: Node<'a>, value: Value, state: &mut State) {
        let absent = matches!(value, Value::Null | Value::Maybe) && self.unannotated;
        if self.model.ty(receiver).nullable_underlying().is_some() {
            if access.name().is_some_and(|n| n.text() == "Value") {
                if absent {
                    self.fact(Fact::EmptyNullable, access);
                }
                self.narrow(receiver, Value::NotNull, state);
            }
            return;
        }
        let instance = self.model.member(access).or_else(|| access.name().and_then(|n| self.model.member(n)));
        if instance.is_some_and(|m| {
            !m.is_static() && !m.is_extension() && matches!(m.kind, MemberKind::Method | MemberKind::Property | MemberKind::Field | MemberKind::Event)
        }) {
            if absent {
                self.fact(Fact::NullDereference, receiver);
            }
            self.narrow_reference(receiver, state);
        }
    }

    /// A call may return `null`, reject it as an argument or write to `out` variables.
    fn call(&mut self, node: Node<'a>, state: &mut State) -> (Value, bool) {
        let ty = self.model.ty(node);
        let mut reaches = node.expr().is_none_or(|e| self.eval(e, state).1);
        let method = self.model.call(node);
        let library = method.filter(|m| !m.container.is_source() && self.unannotated);
        let skipped = method.map_or(0, |m| self.model.receiver_parameters(node, m));
        let mut lone = Vec::new();
        for (index, a) in node.args().enumerate() {
            let param = library.and_then(|m| match a.name() {
                Some(name) => m.params.iter().find(|p| p.name == name.text()),
                None => m.param_for(index + skipped),
            });
            let marked = |p: &&Param<'a>, word: &str| p.attributes.iter().any(|x| x.ty.def().is_some_and(|d| d.name.contains(word)));
            if let Some(i) =
                Some(a).filter(|a| a.has_modifier("out")).and_then(Node::expr).and_then(|e| self.slot(e).or_else(|| e.walk().find_map(|d| self.declared(d))))
            {
                let absent = param.is_some_and(|p| p.ty.ann == Ann::Nullable || marked(&p, "MaybeNull"));
                state[i] = if absent && self.types[i].is_reference_type() { Value::Maybe } else { initial(self.types[i]) };
                continue;
            }
            let Some(e) = a.expr() else { continue };
            let (value, done) = self.eval(e, state);
            reaches &= done;
            let promised = method.and_then(|m| match a.name() {
                Some(name) => m.params.iter().find(|p| p.name == name.text()),
                None => m.param_for(index + skipped),
            });
            if let Some(p) = promised.filter(|p| !p.attributes.is_empty()) {
                self.check_range(value, p.attributes, e);
                let marked = self.check_disallowed(value, p.ty, p.attributes, e);
                if let Some(i) = Some(e.unparen()).filter(|e| marked && e.is(Kind::Identifier)).and_then(|e| self.slot(e)) {
                    state[i] = Value::NotNull;
                }
            }
            if let (Value::Bool(b), true) = (value, e.unparen().is(Kind::Identifier)) {
                lone.push((e.unparen(), b));
            }
            let expanded = param.is_some_and(|p| p.is_params()) && self.model.ty(e).element().is_none();
            let strict = param.is_some_and(|p| p.ty.is_reference_type() && !p.ty.is_type_param() && p.ty.ann == Ann::NotNull && !marked(&p, "AllowNull"));
            if strict && !expanded {
                if matches!(value, Value::Null | Value::Maybe) {
                    self.fact(Fact::NullArgument, e);
                }
                self.narrow_reference(e, state);
            }
            if let (Value::Int(low, high, not), Some(m)) = (value, method) {
                if m.name == "Sign" && m.container.is_named("System", "Math") {
                    let sign = match (low, high) {
                        _ if low > 0 => Some(1),
                        _ if high < 0 => Some(-1),
                        (0, 0) if not != Some(0) => Some(0),
                        _ => None,
                    };
                    if let Some(sign) = sign {
                        self.fact(Fact::Sign(sign), e);
                    }
                }
            }
        }
        for (e, b) in lone {
            self.note(e, b, !b, None);
        }
        let absent = library.is_some_and(|m| m.ty.ann == Ann::Nullable) && ty.is_reference_type();
        (if absent { Value::Maybe } else { of_type(ty) }, reaches)
    }

    /// `[DisallowNull]` on a parameter or member whose type leaves open whether there is a value.
    fn check_disallowed(&mut self, value: Value, target: Ty<'a>, attributes: &[crate::semantic::symbol::Attr<'a>], e: Node<'a>) -> bool {
        let marked = attributes.iter().any(|a| a.is("System.Diagnostics.CodeAnalysis.DisallowNullAttribute"));
        if self.unannotated || !marked {
            return false;
        }
        let open = |t: Ty<'a>| match t.kind {
            TyKind::Param(p) => {
                let c = p.constraints();
                !c.class && !c.value && !c.not_null && !c.unmanaged && c.types.is_empty()
            }
            _ => false,
        };
        let own = self.model.ty(e);
        let slot = self.slot(e);
        let missing = if target.nullable_underlying().is_some() {
            matches!(value, Value::Any | Value::Maybe | Value::Null) && (value == Value::Null || own.nullable_underlying().is_some())
        } else {
            matches!(target.kind, TyKind::Param(_))
                && open(own)
                && (own.ann != Ann::Nullable && !self.model.local(e.unparen()).is_some_and(allows_null)
                    || slot.is_some_and(|_| self.model.local(e.unparen()).is_some_and(|l| !l.is_parameter())))
                && matches!(value, Value::Any | Value::Maybe)
                && !e.unparen().is_any(&[Kind::DefaultExpression, Kind::PostfixUnaryExpression, Kind::CastExpression])
                && slot.is_none_or(|i| !self.used.contains(&i))
        };
        if missing && (slot.is_some() || !self.tested_before(e)) {
            self.fact(Fact::Disallowed, e);
        }
        true
    }

    fn narrow_reference(&mut self, receiver: Node<'a>, state: &mut State) {
        if let Some(i) = self.slot(receiver).filter(|i| self.types[*i].is_type_param()) {
            self.used.insert(i);
        }
        if let Some(i) = self.slot(receiver).filter(|i| self.types[*i].is_reference_type()) {
            state[i] = Value::NotNull;
        }
    }

    fn assignment(&mut self, node: Node<'a>, state: &mut State) -> (Value, bool) {
        let (Some(left), Some(right)) = (node.left(), node.right()) else { return (Value::Any, true) };
        if left.is_any(&[Kind::TupleExpression, Kind::DeclarationExpression]) {
            let (_, reaches) = self.eval(right, state);
            self.forget(node, state, true);
            return (Value::Any, reaches);
        }
        let Some(i) = self.slot(left) else {
            self.eval(left, state);
            let (value, reaches) = self.eval(right, state);
            let initializer = node.parent().is_some_and(|p| p.is(Kind::InitializerExpression));
            if let Some(m) = self.model.member(left).filter(|_| node.op() == "=") {
                self.check_range(value, m.attributes(), right);
                if !initializer {
                    self.check_disallowed(value, m.ty, m.attributes(), right);
                }
            }
            return (value, reaches);
        };
        let ty = self.types[i];
        let before = state[i];
        if node.op() == "??=" {
            let mut other = state.clone();
            let (value, reaches) = self.eval(right, &mut other);
            other[i] = fit(value, ty);
            state[i] = if before.plain() == Value::Any { Value::NotNull } else { before };
            if before == Value::Null {
                *state = other;
                return (value, reaches);
            }
            if reaches && before != Value::NotNull {
                *state = join(Some(std::mem::take(state)), Some(other)).unwrap_or_default();
            }
            return (state[i], true);
        }
        let (value, reaches) = self.eval(right, state);
        state[i] = if node.op() == "=" {
            store(value, ty)
        } else if ty.is(Special::String) {
            Value::NotNull
        } else if self.built_in(node) {
            // Operands smaller than `int` are widened, and the result is cut off without notice.
            let op = node.op().trim_end_matches('=');
            match initial(ty) {
                Value::Int(low, _, _) if low >= i128::from(i16::MIN) && !matches!(ty.special(), Special::UInt32 | Special::UInt64) => {
                    arithmetic(op, before, value).map_or_else(|| initial(ty), |v| fit(v, ty))
                }
                _ => store(self.compute(node, op, before, value, ty), ty),
            }
        } else {
            initial(ty)
        };
        (state[i], reaches)
    }
}

fn of_constant(c: &Const) -> Value {
    match c {
        Const::Null => Value::Null,
        Const::Bool(b) => Value::Bool(*b),
        Const::Int(i) => Value::Int(*i, *i, None),
        Const::Str(_) => Value::NotNull,
        Const::Float(_) | Const::Decimal(_) => Value::Any,
    }
}

fn arithmetic(op: &str, a: Value, b: Value) -> Option<Value> {
    let (Value::Int(a1, a2, _), Value::Int(b1, b2, _)) = (a, b) else { return None };
    match op {
        "+" => Value::int(a1.checked_add(b1)?, a2.checked_add(b2)?, None),
        "*" => {
            let corners = [a1.checked_mul(b1)?, a1.checked_mul(b2)?, a2.checked_mul(b1)?, a2.checked_mul(b2)?];
            Value::int(*corners.iter().min()?, *corners.iter().max()?, None)
        }
        "-" => Value::int(a1.checked_sub(b2)?, a2.checked_sub(b1)?, None),
        _ => None,
    }
}

fn is_promised_annotation<'a>(a: &crate::semantic::symbol::Attr<'a>, name: &str) -> bool {
    a.ty.def().is_some_and(|d| d.namespace == "JetBrains.Annotations" && d.name == name)
}

fn promised_ranges<'a>(attributes: &[crate::semantic::symbol::Attr<'a>]) -> Vec<(i128, i128)> {
    let mut out = Vec::new();
    for a in attributes {
        if is_promised_annotation(a, "NonNegativeValueAttribute") {
            out.push((0, i128::MAX));
        } else if is_promised_annotation(a, "ValueRangeAttribute") {
            let bound = |i| a.const_arg(i).and_then(crate::semantic::symbol::Const::as_int);
            if let Some(from) = bound(0) {
                out.push((from, bound(1).unwrap_or(from)));
            }
        }
    }
    out
}
