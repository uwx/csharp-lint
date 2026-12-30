//! The compiler's nullable reference analysis.
//!
//! Walks each function from start to end and tracks which variables and members may be null.
//! A slot that was never written has the state its declared type promises.

use cslint_lint::semantic::bind::{LocalKind, LocalRef, Model, Sym};
use cslint_lint::semantic::symbol::{Attr, AttrValue, Const, Flags, MemberKind, MemberRef, Param};
use cslint_lint::semantic::ty::{Ann, Ty};
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx, Safety, replace};
use cslint_rules_base::nullable_types::disagree;
use rustc_hash::{FxHashMap, FxHashSet};

pub const CHECKS: &[Check] = &[
    Check {
        ids: &[
            "CS8597", "CS8600", "CS8601", "CS8602", "CS8603", "CS8604", "CS8605", "CS8618", "CS8625", "CS8629", "CS8632", "CS8762", "CS8763", "CS8774",
            "CS8775", "CS8777", "CS8825", "CS9264",
        ],
        kinds: &[Kind::CompilationUnit],
        run: analyze,
    },
    Check {
        ids: &["CS8609", "CS8610", "CS8613", "CS8614", "CS8616", "CS8617", "CS8764", "CS8765", "CS8766", "CS8767", "CS8768", "CS8769"],
        kinds: &[Kind::MethodDeclaration, Kind::PropertyDeclaration, Kind::IndexerDeclaration],
        run: contracts,
    },
    Check { ids: &["CS8776"], kinds: &[Kind::Attribute], run: unknown_member },
];

/// Whether a value may be null.
type Maybe = bool;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Root<'a> {
    Local(LocalRef<'a>),
    This,
    Static,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Step<'a> {
    Member(MemberRef<'a>),
    /// A named or numbered tuple element.
    Element(&'a str),
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct Slot<'a> {
    root: Root<'a>,
    path: Vec<Step<'a>>,
}

#[derive(Clone, Default, PartialEq)]
struct State<'a> {
    dead: bool,
    slots: FxHashMap<Slot<'a>, Maybe>,
}

struct Flow<'a, 'm> {
    model: &'m Model<'a>,
    /// What each slot's declared type promises.
    declared: FxHashMap<Slot<'a>, Maybe>,
    found: FxHashSet<(u32, u32, &'static str)>,
    quiet: u32,
    breaks: Vec<State<'a>>,
    continues: Vec<State<'a>>,
    /// Everything that may hold when the innermost `try` is left by an exception.
    thrown: Vec<State<'a>>,
    /// Declared result; `None` where returns are not checked.
    result: Option<Ty<'a>>,
    exits: State<'a>,
    /// State<'a> of the receiver inside `a?.b`.
    receivers: Vec<Option<Slot<'a>>>,
    /// What attributes promise about the end of the function.
    duties: Vec<Duty<'a>>,
    /// `[DoesNotReturn]`.
    never_returns: bool,
    /// Parameters of `[return: NotNullIfNotNull]`.
    follows: Vec<Slot<'a>>,
}

/// A slot that must not be null when the function returns, or returns the given value.
#[derive(Clone)]
struct Duty<'a> {
    slot: Slot<'a>,
    when: Option<bool>,
    ids: (&'static str, &'static str),
}

fn dead<'a>() -> State<'a> {
    State { dead: true, slots: FxHashMap::default() }
}

fn promises_null<'a>(ty: Ty<'a>) -> Maybe {
    ty.ann == Ann::Nullable || ty.nullable_underlying().is_some()
}

/// `var (a, b) = ...` infers nullable types, but the parts hold what they were taken from.
fn local_promise<'a>(l: LocalRef<'a>) -> Maybe {
    l.kind != LocalKind::Deconstruction && promises_null(l.ty)
}

/// A reference type that must not hold null.
fn rejects_null<'a>(ty: Ty<'a>) -> bool {
    let promised = ty.ann == Ann::NotNull || ty.is_type_param() && ty.ann != Ann::Nullable;
    promised && ty.is_reference_type() && !ty.has_error()
}

/// An unconstrained `T` may stand for a type that rejects null, so its `default` is suspicious.
fn rejects_default<'a>(ty: Ty<'a>, value: Node<'a>) -> bool {
    ty.is_type_param() && ty.ann != Ann::Nullable && !ty.is_value_type() && value.unparen().is(Kind::DefaultExpression)
}

/// `null` itself, or a `default` that certainly means it.
fn is_null_literal<'a>(model: &Model<'a>, node: Node<'a>) -> bool {
    let n = node.unparen();
    n.is(Kind::NullLiteral) || n.is(Kind::DefaultExpression) && !(if n.ty().is_some() { model.ty(n) } else { model.converted(n) }).is_type_param()
}

fn when<'a>(attributes: &[Attr<'a>], name: &str) -> Option<bool> {
    let a = attributes.iter().find(|a| a.is(name))?;
    a.args.first().and_then(|v| if let AttrValue::Const(Const::Bool(b)) = v { Some(*b) } else { None })
}

fn has<'a>(attributes: &[Attr<'a>], name: &str) -> bool {
    attributes.iter().any(|a| a.is(name))
}

impl<'a, 'm> Flow<'a, 'm> {
    fn report(&mut self, id: &'static str, at: Node<'a>, state: &State<'a>) {
        if self.quiet == 0 && !state.dead && self.model.nullable_at(at).warnings {
            self.found.insert((at.start(), at.end(), id));
        }
    }

    fn get(&self, slot: &Slot<'a>, state: &State<'a>) -> Maybe {
        state.slots.get(slot).or_else(|| self.declared.get(slot)).copied().unwrap_or(false)
    }

    fn set(&mut self, slot: Slot<'a>, value: Maybe, state: &mut State<'a>) {
        // Whatever was known about members of the old value is gone.
        state.slots.retain(|s, _| !(s.root == slot.root && s.path.len() > slot.path.len() && s.path.starts_with(&slot.path)));
        state.slots.insert(slot, value);
        self.note_throw(state);
    }

    fn note_throw(&mut self, state: &State<'a>) {
        if let Some(t) = self.thrown.pop() {
            let joined = self.join(t, state.clone());
            self.thrown.push(joined);
        }
    }

    fn learn(&self, slot: Option<Slot<'a>>, value: Maybe, state: &mut State<'a>) {
        if let Some(s) = slot {
            state.slots.insert(s, value);
        }
    }

    fn join(&self, mut a: State<'a>, b: State<'a>) -> State<'a> {
        if a.dead {
            return b;
        }
        if b.dead {
            return a;
        }
        for (k, v) in &b.slots {
            let old = self.get(k, &a);
            a.slots.insert(k.clone(), old || *v);
        }
        for (k, v) in a.slots.iter_mut() {
            if !b.slots.contains_key(k) {
                *v |= self.declared.get(k).copied().unwrap_or(false);
            }
        }
        a
    }

    fn slot(&mut self, node: Node<'a>) -> Option<Slot<'a>> {
        let node = node.unparen();
        let promised = |me: &Self| promises_null(me.model.ty(node));
        let slot = match node.kind() {
            Kind::Identifier => match self.model.sym(node) {
                Sym::Local(l) => {
                    let slot = Slot { root: Root::Local(l), path: vec![] };
                    self.declared.entry(slot.clone()).or_insert_with(|| local_promise(l));
                    return Some(slot);
                }
                Sym::Member(m) if m.is_field() || m.is_property() || m.kind == MemberKind::Event => {
                    Slot { root: if m.is_static() { Root::Static } else { Root::This }, path: vec![Step::Member(m)] }
                }
                _ => return None,
            },
            Kind::This => return Some(Slot { root: Root::This, path: vec![] }),
            Kind::MemberAccessExpression if node.expr().is_some_and(|e| self.model.ty(e).tuple_elements().is_some()) && self.model.member(node).is_none() => {
                let mut base = self.slot(node.expr()?)?;
                base.path.push(Step::Element(node.name()?.text()));
                base
            }
            Kind::MemberAccessExpression => {
                let m = self.model.member(node).filter(|m| (m.is_field() || m.is_property() || m.kind == MemberKind::Event) && !m.is_extension())?;
                if m.is_static() {
                    Slot { root: Root::Static, path: vec![Step::Member(m)] }
                } else {
                    let mut base = self.slot(node.expr()?)?;
                    base.path.push(Step::Member(m));
                    base
                }
            }
            Kind::MemberBindingExpression => {
                let m = self.model.member(node).filter(|m| m.is_field() || m.is_property())?;
                let mut base = self.receivers.last().cloned().flatten()?;
                base.path.push(Step::Member(m));
                base
            }
            Kind::ConditionalAccessExpression => {
                let base = self.slot(node.expr()?);
                self.receivers.push(base);
                let slot = access_part(node).and_then(|p| self.slot(p));
                self.receivers.pop();
                return slot;
            }
            Kind::CastExpression if self.model.ty(node).is_reference_type() => return self.slot(node.expr()?),
            Kind::PostfixUnaryExpression if node.op() == "!" => return self.slot(node.expr()?),
            Kind::AssignmentExpression if node.op() == "=" => return self.slot(node.left()?),
            _ => return None,
        };
        let value = promised(self);
        self.declared.entry(slot.clone()).or_insert(value);
        Some(slot)
    }

    /// The value turned out not to be null, and neither were the receivers it was reached through.
    fn learn_not_null(&mut self, node: Node<'a>, state: &mut State<'a>) {
        let node = node.unparen();
        match node.kind() {
            Kind::ConditionalAccessExpression => {
                if let Some(e) = node.expr() {
                    self.learn_not_null(e, state);
                }
                let slot = self.slot(node);
                self.learn(slot, false, state);
            }
            Kind::AsExpression | Kind::CastExpression => {
                if let Some(e) = node.expr().or_else(|| node.left()) {
                    self.learn_not_null(e, state);
                }
            }
            Kind::AssignmentExpression => {
                if let Some(e) = node.left() {
                    self.learn_not_null(e, state);
                }
            }
            _ => {
                let slot = self.slot(node);
                self.learn(slot, false, state);
            }
        }
    }

    fn dereference(&mut self, receiver: Node<'a>, value: Maybe, state: &mut State<'a>) {
        // A struct is never null, whatever its members are called.
        let ty = self.model.ty(receiver);
        if value && !(ty.is_value_type() && ty.nullable_underlying().is_none()) {
            self.report("CS8602", receiver, state);
            self.learn_not_null(receiver, state);
        }
    }

    /// Evaluates an expression and checks the value against the type it is stored in.
    fn stored(&mut self, value: Node<'a>, target: Ty<'a>, ids: (&'static str, &'static str), state: &mut State<'a>) -> Maybe {
        let maybe = self.eval(value, state);
        if maybe && (rejects_null(target) || rejects_default(target, value)) {
            let literal = is_null_literal(self.model, value);
            self.report(if literal { ids.0 } else { ids.1 }, value, state);
        }
        maybe
    }

    fn eval_all(&mut self, nodes: impl Iterator<Item = Node<'a>>, state: &mut State<'a>) {
        for n in nodes {
            self.eval(n, state);
        }
    }

    fn arguments(&mut self, call: Node<'a>, state: &mut State<'a>) {
        let method = self.model.call(call);
        let reduced = self.model.flags(call) & cslint_lint::semantic::bind::REDUCED != 0;
        let args: Vec<Node<'a>> = call.args().collect();
        let parameter = |i: usize, a: Node<'a>| -> Option<&'a Param<'a>> {
            let m = method?;
            if let Some(n) = a.name().filter(|n| n.field() == Field::Name) {
                return m.params.iter().find(|p| p.name == n.text());
            }
            m.params.get(i + usize::from(reduced)).or_else(|| m.params.last().filter(|p| p.is_params()))
        };
        let mut after: Vec<(Node<'a>, &'a Param<'a>)> = Vec::new();
        for (i, a) in args.iter().enumerate() {
            let Some(e) = a.expr() else { continue };
            let p = parameter(i, *a);
            if a.has_modifier("out") {
                if let Some(p) = p {
                    after.push((e, p));
                }
                continue;
            }
            let maybe = self.eval(e, state);
            let Some(p) = p else { continue };
            // Inferred type arguments follow the argument, so only fixed types reject null.
            let inferred = method.is_some_and(|m| m.type_params.iter().any(|t| Ty::param(self.model.project.world, t).same(p.ty)));
            let target = if inferred {
                Ty::error(self.model.project.world)
            } else if p.ty.is_type_param() {
                self.out_type(call, p)
            } else {
                self.model.converted(e)
            };
            let declared = if p.is_params() && !target.same(p.ty) { p.ty.element().unwrap_or(p.ty) } else { p.ty };
            let strict = rejects_null(declared) || declared.is_type_param() && rejects_null(target);
            if maybe && strict && !inferred && !has(p.attributes, "AllowNullAttribute") {
                let bare = e.unparen();
                let literal = bare.is(Kind::NullLiteral) || bare.is(Kind::DefaultExpression) && bare.ty().is_none();
                let by_ref = a.has_modifier("ref");
                self.report(
                    if literal {
                        "CS8625"
                    } else if by_ref {
                        "CS8601"
                    } else {
                        "CS8604"
                    },
                    e,
                    state,
                );
                // The compiler reports each value once.
                self.learn_not_null(e, state);
            }
            if has(p.attributes, "NotNullAttribute") {
                self.learn_not_null(e, state);
            }
        }
        for (e, p) in after {
            let declares = e.is(Kind::DeclarationExpression);
            let promised = promises_null(self.out_type(call, p)) || has(p.attributes, "MaybeNullAttribute") || has(p.attributes, "MaybeNullWhenAttribute");
            let slot = if declares { self.declared_slot(e) } else { self.slot(e) };
            if !declares {
                let target = self.model.ty(e);
                // Discards and forgiven targets take anything.
                let forgiven = e.is_any(&[Kind::PostfixUnaryExpression, Kind::Discard]) || e.text() == "_" && self.slot(e).is_none();
                if promised && !forgiven && !self.may_leave_null(e) && rejects_null(target) {
                    self.report(if self.is_local(e) { "CS8600" } else { "CS8601" }, e, state);
                }
            }
            if let Some(s) = slot {
                self.set(s, promised, state);
            }
        }
        if let Some(m) = method {
            for a in m.attributes().iter().filter(|a| a.is("MemberNotNullAttribute")) {
                self.members_not_null(m, a, 0, state);
            }
            if has(m.attributes(), "DoesNotReturnAttribute") {
                *state = dead();
            }
        }
    }

    fn members_not_null(&mut self, m: MemberRef<'a>, a: &Attr<'a>, skip: usize, state: &mut State<'a>) {
        let mut names = Vec::new();
        for v in a.args.iter().skip(skip) {
            match v {
                AttrValue::Const(Const::Str(s)) => names.push(s.clone()),
                AttrValue::Array(items) => {
                    names.extend(items.iter().filter_map(|i| if let AttrValue::Const(Const::Str(s)) = i { Some(s.clone()) } else { None }))
                }
                _ => {}
            }
        }
        for n in names {
            for f in m.container.members().named(&n) {
                let root = if f.is_static() { Root::Static } else { Root::This };
                state.slots.insert(Slot { root, path: vec![Step::Member(f)] }, false);
            }
        }
    }

    /// Type of an `out` parameter with the type arguments of this call.
    fn out_type(&self, call: Node<'a>, p: &'a Param<'a>) -> Ty<'a> {
        let (Some(m), Some(info)) = (self.model.call(call), self.model.info(call)) else { return p.ty };
        p.ty.substitute(self.model.project.world, &|t| {
            if let Some(i) = m.type_params.iter().position(|x| *x == t) {
                return info.type_args.get(i).copied();
            }
            let d = info.owner.def()?;
            d.all_type_params().iter().position(|x| *x == t).and_then(|i| info.owner.args().get(i).copied())
        })
    }

    /// `[MaybeNullWhen(false)] out T value` may be assigned null.
    fn may_leave_null(&self, node: Node<'a>) -> bool {
        self.model.sym(node.unparen()).local().is_some_and(|l| l.is_parameter() && l.decl.find_all(Kind::AttributeList).any(|a| a.text().contains("MaybeNull")))
    }

    fn is_local(&self, node: Node<'a>) -> bool {
        matches!(self.model.sym(node.unparen()), Sym::Local(l) if !l.is_parameter())
    }

    fn declared_slot(&mut self, node: Node<'a>) -> Option<Slot<'a>> {
        let local = self.model.declared(node).or_else(|| node.descendants().find_map(|n| self.model.declared(n)))?;
        let slot = Slot { root: Root::Local(local), path: vec![] };
        self.declared.entry(slot.clone()).or_insert_with(|| local_promise(local));
        Some(slot)
    }

    /// Evaluates an expression; the result says whether its value may be null.
    fn eval(&mut self, node: Node<'a>, state: &mut State<'a>) -> Maybe {
        let ty = self.model.ty(node);
        match node.kind() {
            Kind::ParenthesizedExpression | Kind::CheckedExpression => node.expr().is_some_and(|e| self.eval(e, state)),
            Kind::NullLiteral => true,
            Kind::DefaultExpression => {
                let t = if ty.is_known() { ty } else { self.model.converted(node) };
                t.is_reference_type() || t.nullable_underlying().is_some() || t.is_type_param() && !t.is_value_type()
            }
            Kind::PostfixUnaryExpression if node.op() == "!" => {
                self.quiet += 1;
                if let Some(e) = node.expr() {
                    // Only the operand's own value is forgiven, not what it was reached through.
                    self.quiet -= 1;
                    self.eval(e, state);
                    self.quiet += 1;
                    self.learn_not_null(e, state);
                }
                self.quiet -= 1;
                false
            }
            Kind::Identifier => match self.slot(node) {
                Some(s) => self.get(&s, state),
                None => false,
            },
            Kind::MemberAccessExpression => {
                let Some(receiver) = node.expr() else { return false };
                if matches!(self.model.sym(receiver), Sym::Type(_) | Sym::Namespace(_)) && self.model.is_type_name(receiver)
                    || matches!(self.model.sym(receiver), Sym::Namespace(_))
                {
                    return self.slot(node).map_or_else(|| promises_null(ty), |s| self.get(&s, state));
                }
                let value = self.eval(receiver, state);
                let name = node.name().map_or("", Node::text);
                if self.model.ty(receiver).nullable_underlying().is_some() {
                    if name == "Value" && value {
                        self.report("CS8629", receiver, state);
                        self.learn_not_null(receiver, state);
                    }
                    return false;
                }
                // Extension methods accept what their first parameter accepts.
                let extension = self.model.member(node).filter(|m| m.is_extension());
                if let Some(m) = extension {
                    if m.params.first().is_some_and(|p| value && rejects_null(p.ty)) {
                        self.report("CS8604", receiver, state);
                        self.learn_not_null(receiver, state);
                    }
                    return promises_null(ty);
                }
                self.dereference(receiver, value, state);
                match self.slot(node) {
                    Some(s) => self.get(&s, state),
                    None => promises_null(ty),
                }
            }
            Kind::MemberBindingExpression => match self.slot(node) {
                Some(s) => self.get(&s, state),
                None => promises_null(ty),
            },
            Kind::ElementAccessExpression => {
                if let Some(r) = node.expr() {
                    let value = self.eval(r, state);
                    self.dereference(r, value, state);
                }
                self.arguments(node, state);
                // Slices are new values.
                promises_null(ty) && !node.expr().is_some_and(|r| self.model.ty(r).same(ty))
            }
            Kind::ElementBindingExpression => {
                self.arguments(node, state);
                promises_null(ty)
            }
            Kind::InvocationExpression => {
                if node.expr().is_some_and(|c| c.text() == "nameof") {
                    return false;
                }
                if let Some(c) = node.expr() {
                    let value = self.eval(c, state);
                    // Calling a delegate dereferences it.
                    if self.model.call(node).is_none_or(|m| m.container.is_delegate()) && self.model.ty(c).is_delegate() {
                        self.dereference(c, value, state);
                    }
                }
                self.arguments(node, state);
                let Some(m) = self.model.call(node) else { return promises_null(ty) };
                let attributes = m.return_attributes();
                if let Some(a) = attributes.iter().find(|a| a.is("NotNullIfNotNullAttribute")) {
                    let name = a.args.first().and_then(|v| if let AttrValue::Const(Const::Str(s)) = v { Some(s.as_str()) } else { None });
                    let at = m.params.iter().position(|p| Some(p.name) == name);
                    let reduced = usize::from(self.model.flags(node) & cslint_lint::semantic::bind::REDUCED != 0);
                    let source =
                        at.and_then(|i| if i < reduced { node.expr().and_then(Node::expr) } else { node.args().nth(i - reduced).and_then(Node::expr) });
                    if let Some(s) = source {
                        self.quiet += 1;
                        let maybe = self.eval(s, &mut state.clone());
                        self.quiet -= 1;
                        return maybe;
                    }
                }
                promises_null(ty) && !has(attributes, "NotNullAttribute") || has(attributes, "MaybeNullAttribute") && !ty.is_value_type()
            }
            Kind::ConditionalAccessExpression => {
                let Some(receiver) = node.expr() else { return false };
                self.eval(receiver, state);
                let mut taken = state.clone();
                self.learn_not_null(receiver, &mut taken);
                // Asking implies that null is possible.
                let slot = self.slot(receiver);
                self.learn(slot.clone(), true, state);
                self.receivers.push(slot);
                if let Some(p) = access_part(node) {
                    self.eval(p, &mut taken);
                }
                self.receivers.pop();
                *state = self.join(std::mem::replace(state, dead()), taken);
                !ty.is_void()
            }
            Kind::BinaryExpression if node.op() == "??" => {
                let (Some(l), Some(r)) = (node.left(), node.right()) else { return false };
                self.eval(l, state);
                let mut empty = state.clone();
                self.learn_not_null(l, state);
                let slot = self.slot(l);
                self.learn(slot, true, &mut empty);
                let maybe = self.eval(r, &mut empty);
                *state = self.join(std::mem::replace(state, dead()), empty);
                maybe
            }
            Kind::BinaryExpression if matches!(node.op(), "&&" | "||" | "==" | "!=") => self.both(node, state),
            Kind::IsPatternExpression | Kind::IsExpression => self.both(node, state),
            Kind::PrefixUnaryExpression if node.op() == "!" => self.both(node, state),
            Kind::AssignmentExpression => self.assignment(node, state),
            Kind::ConditionalExpression => {
                let Some(c) = node.condition() else { return false };
                let (mut yes, mut no) = self.condition(c, state);
                let a = node.child(Field::Consequence).is_some_and(|e| self.eval(e, &mut yes)) && !yes.dead;
                let b = node.child(Field::Alternative).is_some_and(|e| self.eval(e, &mut no)) && !no.dead;
                *state = self.join(yes, no);
                a || b
            }
            Kind::CastExpression => {
                let (Some(e), Some(t)) = (node.expr(), node.ty()) else { return false };
                let value = self.eval(e, state);
                let (from, to) = (self.model.ty(e), self.model.ty(t));
                if value && to.is_value_type() && to.nullable_underlying().is_none() {
                    if from.nullable_underlying().is_some() {
                        self.report("CS8629", node, state);
                    } else if from.is_reference_type() {
                        self.report("CS8605", node, state);
                    }
                    return false;
                }
                if value && rejects_null(to) {
                    self.report("CS8600", node, state);
                }
                value || self.model.member(node).is_some() && promises_null(ty)
            }
            Kind::AsExpression => {
                let source = node.expr().or_else(|| node.left());
                let value = source.is_some_and(|e| self.eval(e, state));
                let certain = source.is_some_and(|e| {
                    matches!(
                        self.model.project.implicit(self.model.ty(e), None, ty),
                        Some(cslint_lint::semantic::relations::Conversion::Identity | cslint_lint::semantic::relations::Conversion::Reference)
                    )
                });
                value || !certain
            }
            Kind::ObjectCreationExpression | Kind::ImplicitObjectCreationExpression => {
                self.arguments(node, state);
                if let Some(i) = node.child(Field::Initializer) {
                    self.initializer(i, state);
                }
                false
            }
            Kind::AwaitExpression => {
                if let Some(e) = node.expr() {
                    let value = self.eval(e, state);
                    self.dereference(e, value, state);
                }
                promises_null(ty)
            }
            Kind::ThrowExpression => {
                self.throw(node.expr(), state);
                false
            }
            Kind::LambdaExpression | Kind::AnonymousMethodExpression => {
                let (result, exits) = (self.result.take(), std::mem::replace(&mut self.exits, dead()));
                let (breaks, continues, thrown) = (std::mem::take(&mut self.breaks), std::mem::take(&mut self.continues), std::mem::take(&mut self.thrown));
                let mut inner = state.clone();
                if let Some(b) = node.body() {
                    self.body(b, &mut inner);
                }
                (self.result, self.exits, self.breaks, self.continues, self.thrown) = (result, exits, breaks, continues, thrown);
                false
            }
            Kind::SwitchExpression => {
                let Some(e) = node.expr() else { return false };
                self.eval(e, state);
                let mut rest = std::mem::replace(state, dead());
                let mut maybe = false;
                let arms: Vec<Node<'a>> =
                    node.descendants().filter(|n| n.is(Kind::SwitchExpressionArm) && n.ancestor(Kind::SwitchExpression) == Some(node)).collect();
                for arm in arms {
                    let Some(p) = arm.child(Field::Pattern) else { continue };
                    let (mut yes, no) = self.pattern(Some(e), p, rest);
                    rest = no;
                    if let Some(w) = arm.find(Kind::WhenClause).and_then(|w| w.condition().or_else(|| w.expr()).or_else(|| w.first_named())) {
                        let (t, f) = self.condition(w, &yes);
                        yes = t;
                        rest = self.join(rest, f);
                    }
                    if let Some(v) = arm.expr() {
                        maybe |= self.eval(v, &mut yes) && !yes.dead;
                    }
                    *state = self.join(std::mem::replace(state, dead()), yes);
                }
                maybe
            }
            Kind::DeclarationExpression => {
                if let Some(s) = self.declared_slot(node) {
                    let value = self.declared[&s];
                    self.set(s, value, state);
                }
                false
            }
            Kind::TypeofExpression | Kind::SizeofExpression | Kind::QueryExpression => false,
            Kind::Argument => node.expr().is_some_and(|e| self.eval(e, state)),
            Kind::WithExpression => {
                if let Some(e) = node.expr() {
                    let value = self.eval(e, state);
                    self.dereference(e, value, state);
                }
                if let Some(i) = node.child(Field::Initializer).or_else(|| node.find(Kind::InitializerExpression)) {
                    self.initializer(i, state);
                }
                false
            }
            _ => {
                let children: Vec<Node<'a>> = node
                    .named()
                    .filter(|c| {
                        c.kind().is_expression()
                            || c.is_any(&[
                                Kind::Argument,
                                Kind::ArgumentList,
                                Kind::Interpolation,
                                Kind::InitializerExpression,
                                Kind::AnonymousObjectMember,
                                Kind::SpreadElement,
                            ])
                    })
                    .collect();
                self.eval_all(children.into_iter(), state);
                false
            }
        }
    }

    fn both(&mut self, node: Node<'a>, state: &mut State<'a>) -> Maybe {
        let (a, b) = self.condition(node, state);
        *state = self.join(a, b);
        false
    }

    fn initializer(&mut self, node: Node<'a>, state: &mut State<'a>) {
        for e in node.named().collect::<Vec<_>>() {
            if e.is(Kind::AssignmentExpression) {
                let (Some(l), Some(r)) = (e.left(), e.right()) else { continue };
                if r.is(Kind::InitializerExpression) {
                    self.initializer(r, state);
                } else {
                    let open = self.model.member(l).is_some_and(|m| has(m.attributes(), "AllowNullAttribute"));
                    let target = if open { Ty::error(self.model.project.world) } else { self.model.ty(l) };
                    self.stored(r, target, ("CS8625", "CS8601"), state);
                }
            } else {
                self.eval(e, state);
            }
        }
    }

    fn assignment(&mut self, node: Node<'a>, state: &mut State<'a>) -> Maybe {
        let (Some(l), Some(r)) = (node.left(), node.right()) else { return false };
        // Evaluate what the target is reached through, but do not read the target.
        let target = l.unparen();
        match target.kind() {
            Kind::MemberAccessExpression => {
                if let Some(e) = target.expr().filter(|e| !matches!(self.model.sym(*e), Sym::Type(_) | Sym::Namespace(_)) || !self.model.is_type_name(*e)) {
                    let value = self.eval(e, state);
                    self.dereference(e, value, state);
                }
            }
            Kind::ElementAccessExpression => {
                self.eval(target, state);
            }
            Kind::TupleExpression | Kind::DeclarationExpression => {
                self.eval(r, state);
                for n in target.descendants().chain([target]).collect::<Vec<_>>() {
                    let slot = if n.is(Kind::Identifier) {
                        self.slot(n).or_else(|| self.model.declared(n).map(|l| Slot { root: Root::Local(l), path: vec![] }))
                    } else {
                        None
                    };
                    if let Some(s) = slot {
                        // What each part receives is not followed; assume it keeps its promise.
                        self.set(s, false, state);
                    }
                }
                return false;
            }
            _ => {}
        }
        let local = self.is_local(target);
        let open = self.model.member(target).is_some_and(|m| has(m.attributes(), "AllowNullAttribute")) || self.may_leave_null(target);
        // Clearing an array slot with `default` is how generic collections drop references.
        let cleared = target.is(Kind::ElementAccessExpression) && !rejects_null(self.model.ty(target));
        let ty = if open || cleared {
            Ty::error(self.model.project.world)
        } else {
            self.model.sym(target).local().map_or_else(|| self.model.ty(target), |l| if is_inferred(l) { Ty::error(self.model.project.world) } else { l.ty })
        };
        let ids = if local { ("CS8600", "CS8600") } else { ("CS8625", "CS8601") };
        match node.op() {
            "=" => {
                let maybe = self.stored(r, ty, ids, state);
                if let Some(s) = self.slot(target) {
                    self.set(s, maybe, state);
                }
                maybe
            }
            "??=" => {
                let mut kept = state.clone();
                self.learn_not_null(target, &mut kept);
                let maybe = self.stored(r, ty, ids, state);
                if let Some(s) = self.slot(target) {
                    self.set(s, maybe, state);
                }
                *state = self.join(std::mem::replace(state, dead()), kept);
                maybe
            }
            _ => {
                self.eval(target, state);
                self.eval(r, state);
                if self.model.ty(node).is_string() || self.model.ty(target).is_delegate() {
                    if let Some(s) = self.slot(target) {
                        self.set(s, false, state);
                    }
                }
                false
            }
        }
    }

    fn throw(&mut self, value: Option<Node<'a>>, state: &mut State<'a>) {
        if let Some(e) = value {
            if self.eval(e, state) {
                self.report("CS8597", e, state);
            }
        }
        *state = dead();
    }

    /// States after a condition was true and false.
    fn condition(&mut self, node: Node<'a>, state: &State<'a>) -> (State<'a>, State<'a>) {
        let node = node.unparen();
        let mut state = state.clone();
        if let Some(Const::Bool(b)) = self.model.constant(node) {
            return if *b { (state, dead()) } else { (dead(), state) };
        }
        match node.kind() {
            Kind::PrefixUnaryExpression if node.op() == "!" => {
                let Some(e) = node.expr() else { return (state.clone(), state) };
                let (a, b) = self.condition(e, &state);
                return (b, a);
            }
            Kind::BinaryExpression if matches!(node.op(), "&&" | "||") => {
                let (Some(l), Some(r)) = (node.left(), node.right()) else { return (state.clone(), state) };
                let (a, b) = self.condition(l, &state);
                return if node.op() == "&&" {
                    let (t, f) = self.condition(r, &a);
                    (t, self.join(b, f))
                } else {
                    let (t, f) = self.condition(r, &b);
                    (self.join(a, t), f)
                };
            }
            Kind::BinaryExpression if matches!(node.op(), "==" | "!=") => {
                let (Some(l), Some(r)) = (node.left(), node.right()) else { return (state.clone(), state) };
                let (lv, rv) = (self.eval(l, &mut state), self.eval(r, &mut state));
                let is_null = |n: Node<'a>| n.unparen().is(Kind::NullLiteral);
                // User-defined operators are calls whose parameters may reject null.
                if let Some(m) = self.model.member(node).filter(|m| m.params.len() == 2) {
                    for (e, maybe, p) in [(l, lv, &m.params[0]), (r, rv, &m.params[1])] {
                        if maybe && rejects_null(p.ty) {
                            self.report(if is_null(e) { "CS8625" } else { "CS8604" }, e, &state);
                            if !is_null(e) {
                                self.learn_not_null(e, &mut state);
                            }
                        }
                    }
                }
                let (mut same, mut different) = (state.clone(), state);
                if is_null(r) || is_null(l) {
                    let tested = if is_null(r) { l } else { r };
                    let slot = self.slot(tested).filter(|_| !tested.unparen().is(Kind::ConditionalAccessExpression));
                    self.learn(slot, true, &mut same);
                    self.learn_not_null(tested, &mut different);
                } else {
                    // Equal to something that is not null.
                    if !rv {
                        self.learn_not_null(l, &mut same);
                    }
                    if !lv {
                        self.learn_not_null(r, &mut same);
                    }
                    let truth = |me: &Self, n: Node<'a>| if let Some(Const::Bool(b)) = me.model.constant(n) { Some(*b) } else { None };
                    // `x?.Any() == true`
                    if truth(self, r) == Some(true) && l.unparen().is(Kind::ConditionalAccessExpression) {
                        // `x?.Try(out y) == true` only holds when the call happened and returned true.
                        if let (Some(e), Some(part)) = (l.unparen().expr(), access_part(l.unparen())) {
                            self.quiet += 1;
                            let mut reached = different.clone();
                            self.learn_not_null(e, &mut reached);
                            let slot = self.slot(e);
                            self.receivers.push(slot);
                            same = self.condition(part, &reached).0;
                            self.receivers.pop();
                            self.quiet -= 1;
                        }
                    } else if truth(self, r) == Some(true) {
                        self.quiet += 1;
                        (same, different) = self.condition(l, &different.clone());
                        self.quiet -= 1;
                    }
                }
                return if node.op() == "==" { (same, different) } else { (different, same) };
            }
            Kind::IsPatternExpression => {
                let (Some(e), Some(p)) = (node.expr(), node.child(Field::Pattern)) else { return (state.clone(), state) };
                self.eval(e, &mut state);
                return self.pattern(Some(e), p, state);
            }
            Kind::IsExpression => {
                let Some(e) = node.expr().or_else(|| node.left()) else { return (state.clone(), state) };
                self.eval(e, &mut state);
                let (mut yes, no) = (state.clone(), state);
                self.learn_not_null(e, &mut yes);
                return (yes, no);
            }
            Kind::MemberAccessExpression if node.name().is_some_and(|n| n.text() == "HasValue") => {
                self.eval(node, &mut state);
                let (mut yes, mut no) = (state.clone(), state);
                if let Some(e) = node.expr() {
                    self.learn_not_null(e, &mut yes);
                    let slot = self.slot(e);
                    self.learn(slot, true, &mut no);
                }
                return (yes, no);
            }
            Kind::InvocationExpression => {
                self.eval(node, &mut state);
                let (mut yes, mut no) = (state.clone(), state);
                let Some(m) = self.model.call(node) else { return (yes, no) };
                let reduced = usize::from(self.model.flags(node) & cslint_lint::semantic::bind::REDUCED != 0);
                for (i, a) in node.args().enumerate().collect::<Vec<_>>() {
                    let Some(e) = a.expr() else { continue };
                    let named = a.name().filter(|n| n.field() == Field::Name).map(Node::text);
                    let p = named.and_then(|n| m.params.iter().find(|p| p.name == n)).or_else(|| m.params.get(i + reduced));
                    let Some(p) = p else { continue };
                    if let Some(b) = when(p.attributes, "NotNullWhenAttribute") {
                        self.refine(e, false, if b { &mut yes } else { &mut no });
                    }
                    if let Some(b) = when(p.attributes, "MaybeNullWhenAttribute") {
                        let promised = promises_null(self.out_type(node, p));
                        self.refine(e, promised, if b { &mut no } else { &mut yes });
                    }
                }
                if reduced == 1 {
                    if let (Some(b), Some(r)) = (m.params.first().and_then(|p| when(p.attributes, "NotNullWhenAttribute")), node.expr().and_then(Node::expr)) {
                        self.learn_not_null(r, if b { &mut yes } else { &mut no });
                    }
                }
                for a in m.attributes().iter().filter(|a| a.is("MemberNotNullWhenAttribute")) {
                    let truth = matches!(a.args.first(), Some(AttrValue::Const(Const::Bool(true))));
                    self.members_not_null(m, a, 1, if truth { &mut yes } else { &mut no });
                }
                return (yes, no);
            }
            Kind::AssignmentExpression if node.op() == "=" => {
                self.eval(node, &mut state);
            }
            _ => {
                self.eval(node, &mut state);
                if let Some(m) = self.model.member(node).filter(|m| m.is_property()) {
                    let (mut yes, mut no) = (state.clone(), state);
                    for a in m.attributes().iter().filter(|a| a.is("MemberNotNullWhenAttribute")) {
                        let truth = matches!(a.args.first(), Some(AttrValue::Const(Const::Bool(true))));
                        self.members_not_null(m, a, 1, if truth { &mut yes } else { &mut no });
                    }
                    return (yes, no);
                }
            }
        }
        (state.clone(), state)
    }

    fn refine(&mut self, argument: Node<'a>, value: Maybe, state: &mut State<'a>) {
        let slot = if argument.is(Kind::DeclarationExpression) { self.declared_slot(argument) } else { self.slot(argument) };
        if value {
            self.learn(slot, true, state);
        } else if argument.is(Kind::DeclarationExpression) {
            self.learn(slot, false, state);
        } else {
            self.learn_not_null(argument, state);
        }
    }

    /// States after `subject` matched and did not match. A missing subject is a value without a slot.
    fn pattern(&mut self, subject: Option<Node<'a>>, p: Node<'a>, state: State<'a>) -> (State<'a>, State<'a>) {
        let slot = subject.and_then(|s| self.slot(s));
        self.slot_pattern(subject, slot, p, state)
    }

    fn slot_pattern(&mut self, subject: Option<Node<'a>>, slot: Option<Slot<'a>>, p: Node<'a>, mut state: State<'a>) -> (State<'a>, State<'a>) {
        let not_null = |me: &mut Self, state: &mut State<'a>| match subject {
            Some(s) => me.learn_not_null(s, state),
            None => me.learn(slot.clone(), false, state),
        };
        match p.kind() {
            Kind::ParenthesizedPattern => match p.first_named() {
                Some(i) => self.slot_pattern(subject, slot, i, state),
                None => (state.clone(), state),
            },
            Kind::NegatedPattern => match p.first_named() {
                Some(i) => {
                    let (a, b) = self.slot_pattern(subject, slot, i, state);
                    (b, a)
                }
                None => (state.clone(), state),
            },
            Kind::AndPattern | Kind::OrPattern => {
                let parts: Vec<Node<'a>> = p.named().collect();
                let [l, r] = parts[..] else { return (state.clone(), state) };
                let (a, b) = self.slot_pattern(subject, slot.clone(), l, state);
                if p.is(Kind::AndPattern) {
                    let (t, f) = self.slot_pattern(subject, slot, r, a);
                    (t, self.join(b, f))
                } else {
                    let (t, f) = self.slot_pattern(subject, slot, r, b);
                    (self.join(a, t), f)
                }
            }
            Kind::ConstantPattern => {
                let constant = p.expr().or_else(|| p.first_named());
                let (mut yes, mut no) = (state.clone(), state);
                if constant.is_some_and(|c| c.unparen().is(Kind::NullLiteral)) {
                    self.learn(slot.clone(), true, &mut yes);
                    not_null(self, &mut no);
                } else {
                    not_null(self, &mut yes);
                }
                (yes, no)
            }
            Kind::VarPattern => {
                let maybe = slot.as_ref().map_or_else(|| subject.is_some_and(|s| promises_null(self.model.ty(s))), |s| self.get(s, &state));
                if let Some(s) = self.declared_slot(p) {
                    self.set(s, maybe, &mut state);
                }
                (state, dead())
            }
            Kind::DiscardPattern => (state, dead()),
            _ => {
                let no = state.clone();
                not_null(self, &mut state);
                let mut nested = Vec::new();
                if let Some(c) = p.find(Kind::PropertyPatternClause) {
                    nested.extend(c.find_all(Kind::Subpattern));
                }
                for s in nested {
                    let Some(inner) = s.child(Field::Pattern) else { continue };
                    // `{ A.B: pattern }` reaches through `A`.
                    let mut path = slot.clone();
                    let names: Vec<Node<'a>> =
                        s.children().take_while(|c| !c.is(Kind::Colon)).flat_map(|c| c.walk().collect::<Vec<_>>()).filter(|n| n.is(Kind::Identifier)).collect();
                    for n in &names {
                        let m = self.model.sym(*n).member();
                        path = path.zip(m).map(|(mut p, m)| {
                            p.path.push(Step::Member(m));
                            p
                        });
                        if let Some(slot) = &path {
                            self.declared.entry(slot.clone()).or_insert_with(|| m.is_some_and(|m| promises_null(m.ty)));
                        }
                    }
                    let (yes, _) = self.slot_pattern(None, path, inner, state);
                    state = yes;
                }
                if let Some(c) = p.find(Kind::PositionalPatternClause) {
                    for s in c.find_all(Kind::Subpattern).filter_map(|s| s.child(Field::Pattern)).collect::<Vec<_>>() {
                        state = self.slot_pattern(None, None, s, state).0;
                    }
                }
                if let Some(l) = self.model.declared(p).or_else(|| p.children().find_map(|c| self.model.declared(c))) {
                    self.set(Slot { root: Root::Local(l), path: vec![] }, false, &mut state);
                }
                (state, no)
            }
        }
    }

    fn body(&mut self, body: Node<'a>, state: &mut State<'a>) {
        if body.is(Kind::Block) {
            self.statement(body, state);
        } else {
            let e = if body.is(Kind::ArrowExpressionClause) { body.expr().or_else(|| body.first_named()) } else { Some(body) };
            if let Some(e) = e {
                self.returned(e, state);
            }
        }
    }

    /// Checks what attributes promise wherever the function ends.
    fn leaves(&mut self, at: Node<'a>, value: Option<Node<'a>>, state: &State<'a>) {
        if state.dead {
            return;
        }
        if self.never_returns {
            // An expression body ends behind the expression.
            let end = if at.kind().is_statement() || at.is_leaf() { at } else { at.next_leaf().unwrap_or(at) };
            self.report("CS8763", end, state);
        }
        let known = value.and_then(|v| self.model.constant(v)).and_then(Const::as_bool);
        for d in self.duties.clone() {
            let due = d.when.is_none() || known.is_some() && known == d.when;
            if due && self.get(&d.slot, state) {
                self.report(if d.when.is_some() { d.ids.1 } else { d.ids.0 }, at, state);
            }
        }
    }

    fn returned(&mut self, e: Node<'a>, state: &mut State<'a>) {
        let maybe = self.eval(e, state);
        let at = e.parent().filter(|p| p.is(Kind::ReturnStatement)).unwrap_or(e);
        if !e.unparen().is(Kind::ThrowExpression) {
            self.leaves(at, Some(e), state);
        }
        if maybe && self.follows.clone().iter().any(|s| !self.get(s, state)) {
            self.report("CS8825", at, state);
        }
        let Some(result) = self.result else { return };
        if maybe && (rejects_null(result) || rejects_default(result, e)) && !e.unparen().is(Kind::ThrowExpression) {
            self.report("CS8603", e, state);
        }
    }

    /// Runs a loop until its entry state no longer changes, then once more to report.
    fn repeat(&mut self, state: &mut State<'a>, mut turn: impl FnMut(&mut Self, &mut State<'a>) -> State<'a>) {
        self.quiet += 1;
        let mut entry = state.clone();
        for _ in 0..20 {
            self.breaks.push(dead());
            self.continues.push(dead());
            let mut s = entry.clone();
            turn(self, &mut s);
            self.breaks.pop();
            self.continues.pop();
            let next = self.join(entry.clone(), s);
            if next == entry {
                break;
            }
            entry = next;
        }
        self.quiet -= 1;
        self.breaks.push(dead());
        self.continues.push(dead());
        let mut s = entry;
        let exit = turn(self, &mut s);
        let breaks = self.breaks.pop().unwrap_or_else(dead);
        self.continues.pop();
        *state = self.join(exit, breaks);
    }

    fn block(&mut self, nodes: impl Iterator<Item = Node<'a>>, state: &mut State<'a>) {
        for s in nodes.collect::<Vec<_>>() {
            self.statement(s, state);
        }
    }

    fn end_of_turn(&mut self, state: &mut State<'a>) {
        let c = self.continues.last().cloned().unwrap_or_else(dead);
        *state = self.join(std::mem::replace(state, dead()), c);
    }

    fn declarators(&mut self, declaration: Node<'a>, state: &mut State<'a>) {
        let inferred = declaration.ty().is_some_and(|t| t.text() == "var");
        for d in declaration.find_all(Kind::VariableDeclarator).collect::<Vec<_>>() {
            let Some(local) = self.model.declared(d) else { continue };
            let Some(value) = d.child(Field::Value) else { continue };
            let maybe = self.stored(value, if inferred { Ty::error(self.model.project.world) } else { local.ty }, ("CS8600", "CS8600"), state);
            let slot = Slot { root: Root::Local(local), path: vec![] };
            self.declared.entry(slot.clone()).or_insert_with(|| local_promise(local));
            self.set(slot, maybe, state);
        }
    }

    fn statement(&mut self, node: Node<'a>, state: &mut State<'a>) {
        match node.kind() {
            Kind::Block => self.block(node.named(), state),
            Kind::LocalDeclarationStatement => {
                if let Some(d) = node.find(Kind::VariableDeclaration) {
                    self.declarators(d, state);
                }
            }
            Kind::VariableDeclaration => self.declarators(node, state),
            Kind::LocalFunctionStatement | Kind::EmptyStatement => {}
            Kind::ExpressionStatement => {
                if let Some(e) = node.expr() {
                    self.eval(e, state);
                    // `Debug.Assert(x != null)`
                    let asserted =
                        self.model.call(e).and_then(|m| m.params.iter().position(|p| when(p.attributes, "DoesNotReturnIfAttribute").is_some()).map(|i| (i, m)));
                    if let Some((c, stop)) =
                        asserted.and_then(|(i, m)| Some((e.args().nth(i)?.expr()?, when(m.params[i].attributes, "DoesNotReturnIfAttribute")?)))
                    {
                        self.quiet += 1;
                        let (yes, no) = self.condition(c, state);
                        self.quiet -= 1;
                        *state = if stop { no } else { yes };
                    }
                }
            }
            Kind::IfStatement => {
                let Some(c) = node.condition() else { return };
                let (mut yes, mut no) = self.condition(c, state);
                if let Some(b) = node.child(Field::Consequence) {
                    self.statement(b, &mut yes);
                }
                if let Some(b) = node.child(Field::Alternative).and_then(Node::body) {
                    self.statement(b, &mut no);
                }
                *state = self.join(yes, no);
            }
            Kind::WhileStatement => {
                let (c, b) = (node.condition(), node.body());
                self.repeat(state, |me, s| {
                    let (yes, no) = c.map_or_else(|| (s.clone(), dead()), |c| me.condition(c, s));
                    *s = yes;
                    if let Some(b) = b {
                        me.statement(b, s);
                    }
                    me.end_of_turn(s);
                    no
                });
            }
            Kind::DoStatement => {
                let (c, b) = (node.condition(), node.body());
                self.repeat(state, |me, s| {
                    if let Some(b) = b {
                        me.statement(b, s);
                    }
                    me.end_of_turn(s);
                    let (yes, no) = c.map_or_else(|| (s.clone(), dead()), |c| me.condition(c, s));
                    *s = yes;
                    no
                });
            }
            Kind::ForStatement => {
                for n in node.named().filter(|c| !matches!(c.field(), Field::Update | Field::Condition | Field::Body)).collect::<Vec<_>>() {
                    if n.is(Kind::VariableDeclaration) {
                        self.declarators(n, state)
                    } else {
                        let _ = self.eval(n, state);
                    }
                }
                let (c, b) = (node.condition(), node.body());
                let updates: Vec<Node<'a>> = node.children().filter(|c| c.field() == Field::Update).collect();
                self.repeat(state, |me, s| {
                    let (yes, no) = c.map_or_else(|| (s.clone(), dead()), |c| me.condition(c, s));
                    *s = yes;
                    if let Some(b) = b {
                        me.statement(b, s);
                    }
                    me.end_of_turn(s);
                    me.eval_all(updates.iter().copied(), s);
                    no
                });
            }
            Kind::ForeachStatement => {
                let Some(e) = node.expr() else { return };
                let value = self.eval(e, state);
                self.dereference(e, value, state);
                let item = self.model.ty(node);
                let local = self.model.declared(node);
                if let (Some(l), Some(t)) = (local, node.ty().filter(|t| t.text() != "var")) {
                    if promises_null(item) && rejects_null(l.ty) {
                        self.report("CS8600", node.name().unwrap_or(t), state);
                    }
                }
                let maybe = local.is_some_and(local_promise) || promises_null(item);
                let b = node.body();
                self.repeat(state, |me, s| {
                    let exit = s.clone();
                    if let Some(l) = local {
                        me.set(Slot { root: Root::Local(l), path: vec![] }, maybe, s);
                    }
                    if let Some(b) = b {
                        me.statement(b, s);
                    }
                    me.end_of_turn(s);
                    exit
                });
            }
            Kind::SwitchStatement => {
                let Some(e) = node.condition().or_else(|| node.expr()) else { return };
                self.eval(e, state);
                self.breaks.push(dead());
                let mut rest = std::mem::replace(state, dead());
                let sections: Vec<Node<'a>> =
                    node.descendants().filter(|n| n.is(Kind::SwitchSection) && n.ancestor(Kind::SwitchStatement) == Some(node)).collect();
                let mut entries = Vec::new();
                for s in &sections {
                    let mut entry = dead();
                    for l in s.find_all(Kind::CaseLabel).collect::<Vec<_>>() {
                        let Some(p) = l.child(Field::Pattern) else { continue };
                        let (mut yes, no) = self.pattern(Some(e), p, rest);
                        rest = no;
                        if let Some(w) = l.find(Kind::WhenClause).and_then(|w| w.condition().or_else(|| w.expr()).or_else(|| w.first_named())) {
                            let (t, f) = self.condition(w, &yes);
                            yes = t;
                            rest = self.join(rest, f);
                        }
                        entry = self.join(entry, yes);
                    }
                    entries.push(entry);
                }
                let mut covered = false;
                for (s, mut entry) in sections.iter().zip(entries) {
                    if s.has(Kind::DefaultLabel) {
                        covered = true;
                        entry = self.join(entry, rest.clone());
                    }
                    self.block(s.named().filter(|n| n.kind().is_statement()), &mut entry);
                }
                let breaks = self.breaks.pop().unwrap_or_else(dead);
                *state = if covered { breaks } else { self.join(breaks, rest) };
            }
            Kind::BreakStatement | Kind::ContinueStatement => {
                let list = if node.is(Kind::BreakStatement) { &mut self.breaks } else { &mut self.continues };
                if let Some(old) = list.pop() {
                    let joined = self.join(old, state.clone());
                    if node.is(Kind::BreakStatement) { self.breaks.push(joined) } else { self.continues.push(joined) }
                }
                *state = dead();
            }
            Kind::ReturnStatement => {
                match node.expr() {
                    Some(e) => self.returned(e, state),
                    None => self.leaves(node, None, state),
                }
                let exits = std::mem::replace(&mut self.exits, dead());
                self.exits = self.join(exits, state.clone());
                *state = dead();
            }
            Kind::YieldStatement => {
                if node.has(Kind::KwBreak) {
                    *state = dead();
                } else if let Some(e) = node.expr() {
                    self.eval(e, state);
                }
            }
            Kind::ThrowStatement => self.throw(node.expr(), state),
            Kind::TryStatement => {
                self.thrown.push(state.clone());
                if let Some(b) = node.body().or_else(|| node.find(Kind::Block)) {
                    self.statement(b, state);
                }
                let failed = self.thrown.pop().unwrap_or_else(dead);
                let mut abnormal = failed.clone();
                for c in node.find_all(Kind::CatchClause).collect::<Vec<_>>() {
                    let mut s = failed.clone();
                    if let Some(f) = c.find(Kind::CatchFilterClause).and_then(|f| f.condition().or_else(|| f.expr()).or_else(|| f.first_named())) {
                        s = self.condition(f, &s).0;
                    }
                    if let Some(b) = c.body().or_else(|| c.find(Kind::Block)) {
                        self.statement(b, &mut s);
                    }
                    abnormal = self.join(abnormal, s.clone());
                    *state = self.join(std::mem::replace(state, dead()), s);
                }
                if let Some(b) = node.find(Kind::FinallyClause).and_then(|f| f.body().or_else(|| f.find(Kind::Block))) {
                    let mut any = self.join(abnormal, state.clone());
                    self.statement(b, &mut any);
                    self.quiet += 1;
                    self.statement(b, state);
                    self.quiet -= 1;
                }
            }
            Kind::LockStatement => {
                if let Some(e) = node.expr() {
                    let value = self.eval(e, state);
                    self.dereference(e, value, state);
                }
                if let Some(b) = node.body() {
                    self.statement(b, state);
                }
            }
            _ => {
                for n in node.named().collect::<Vec<_>>() {
                    if n.kind().is_statement() || n.is(Kind::VariableDeclaration) {
                        self.statement(n, state);
                    } else if n.kind().is_expression() {
                        self.eval(n, state);
                    }
                }
            }
        }
    }
}

/// The part of `a?.b` behind the question mark.
fn access_part<'a>(node: Node<'a>) -> Option<Node<'a>> {
    let receiver = node.expr();
    node.named().filter(|n| Some(*n) != receiver).last()
}

fn is_inferred<'a>(local: LocalRef<'a>) -> bool {
    local.decl.parent().and_then(Node::ty).is_some_and(|t| t.text() == "var")
}

fn analyze<'a>(ctx: &mut Ctx<'a, '_>, root: Node<'a>) {
    let model = ctx.model;
    let enabled = |n: Node<'a>| model.nullable_at(n);
    let mut flow = Flow {
        model,
        declared: FxHashMap::default(),
        found: FxHashSet::default(),
        quiet: 0,
        breaks: vec![],
        continues: vec![],
        thrown: vec![],
        result: None,
        exits: dead(),
        receivers: vec![],
        duties: vec![],
        never_returns: false,
        follows: vec![],
    };
    for n in root.walk() {
        if n.is(Kind::NullableType) {
            let inner = n.first_named().map_or_else(|| Ty::error(model.project.world), |t| model.ty(t));
            if inner.is_reference_type() && !enabled(n).annotations {
                if let Some(q) = n.find(Kind::Question) {
                    ctx.report("CS8632", q, "Nullable annotations have no effect where they are not enabled");
                }
            }
        }
        if !enabled(n).warnings {
            continue;
        }
        if let Some(v) = n.child(Field::Value).filter(|v| n.is(Kind::Parameter) && v.unparen().is(Kind::NullLiteral)) {
            if n.ty().is_some_and(|t| rejects_null(model.ty(t))) {
                flow.report("CS8625", v, &State::default());
            }
        }
        // Lambdas are analyzed where they appear; everything else starts from its declaration.
        let constructor = n.is(Kind::ConstructorDeclaration);
        let function = constructor
            || n.is_any(&[
                Kind::MethodDeclaration,
                Kind::OperatorDeclaration,
                Kind::ConversionOperatorDeclaration,
                Kind::LocalFunctionStatement,
                Kind::AccessorDeclaration,
                Kind::DestructorDeclaration,
            ]);
        let arrow = n.is_any(&[Kind::PropertyDeclaration, Kind::IndexerDeclaration]).then(|| n.find(Kind::ArrowExpressionClause)).flatten();
        let initializer = (n.is(Kind::VariableDeclarator) && n.parent().is_some_and(|p| p.parent_kind() == Kind::FieldDeclaration)
            || n.is(Kind::PropertyDeclaration))
        .then(|| n.child(Field::Value))
        .flatten();
        if let (Some(v), Some(m)) = (initializer, model.member_at(n)) {
            let open = has(m.attributes(), "AllowNullAttribute") || has(m.attributes(), "MaybeNullAttribute");
            flow.stored(v, if open { Ty::error(ctx.project.world) } else { m.ty }, ("CS8625", "CS8601"), &mut State::default());
        }
        let Some(body) = arrow.or_else(|| if function { n.body().or_else(|| n.find(Kind::ArrowExpressionClause)) } else { None }) else { continue };
        if body.walk_same_function().any(|x| x.is_any(&[Kind::GotoStatement, Kind::LabeledStatement])) {
            continue;
        }
        flow.result = result_type(ctx, n);
        flow.exits = dead();
        let mut state = State::default();
        // `[AllowNull]` and `[MaybeNull]` parameters may be null whatever their type says.
        for p in n.params() {
            if let Some(l) = model.declared(p) {
                let slot = Slot { root: Root::Local(l), path: vec![] };
                let allowed = p.has(Kind::AttributeList) && p.text().contains("AllowNull");
                flow.declared.insert(slot.clone(), local_promise(l));
                if allowed {
                    state.slots.insert(slot, true);
                }
            }
        }
        if n.is(Kind::LocalFunctionStatement) {
            // Callers decide what captured variables hold.
            for l in model.locals().filter(|l| !n.contains(l.decl)) {
                state.slots.insert(Slot { root: Root::Local(l), path: vec![] }, false);
            }
        }
        let chained = n.child(Field::Initializer).filter(|_| constructor);
        let pending = if constructor && !chained.is_some_and(|i| i.has(Kind::This)) { uninitialized(ctx, n) } else { vec![] };
        for m in &pending {
            let slot = Slot { root: if m.is_static() { Root::Static } else { Root::This }, path: vec![Step::Member(m)] };
            flow.declared.insert(slot.clone(), false);
            state.slots.insert(slot, true);
        }
        if let Some(i) = chained {
            flow.arguments(i, &mut state);
        }
        flow.never_returns = model.member_at(n).is_some_and(|m| has(m.attributes(), "DoesNotReturnAttribute"));
        let named = model.member_at(n).into_iter().flat_map(|m| m.return_attributes()).filter(|a| a.is("NotNullIfNotNullAttribute"));
        let named: Vec<&str> = named.filter_map(|a| a.const_arg(0).and_then(Const::as_str)).collect();
        flow.follows =
            n.params().filter_map(|p| model.declared(p)).filter(|l| named.contains(&l.name)).map(|l| Slot { root: Root::Local(l), path: vec![] }).collect();
        flow.duties = duties(ctx, n);
        for d in &flow.duties {
            if let Some(Step::Member(m)) = d.slot.path.first() {
                flow.declared.entry(d.slot.clone()).or_insert_with(|| promises_null(m.ty));
            }
        }
        flow.body(body, &mut state);
        if body.is(Kind::Block) {
            flow.leaves(body.last_leaf(), None, &state);
        }
        flow.duties.clear();
        flow.never_returns = false;
        let exits = std::mem::replace(&mut flow.exits, dead());
        let end = flow.join(state, exits);
        for m in pending {
            let slot = Slot { root: if m.is_static() { Root::Static } else { Root::This }, path: vec![Step::Member(m)] };
            if !end.dead && end.slots.get(&slot).copied().unwrap_or(false) {
                if let Some(name) = n.name() {
                    let edits = default_init(ctx, m);
                    ctx.report_fix(
                        if m.flags.has(Flags::AUTO) || !m.is_property() { "CS8618" } else { "CS9264" },
                        name,
                        format!("`{}` is still null when this constructor ends", m.name),
                        Safety::Suggestion,
                        edits,
                    );
                }
            }
        }
    }
    // Without a constructor nothing can assign the member in time.
    for (node, t) in model.declared_types().filter(|(n, t)| t.is_class() && enabled(*n).warnings).collect::<Vec<_>>() {
        for is_static in [false, true] {
            let kind = if is_static { MemberKind::StaticConstructor } else { MemberKind::Constructor };
            if t.members().all.iter().any(|m| m.kind == kind && m.decl.is_some_and(|d| d.is(Kind::ConstructorDeclaration))) {
                continue;
            }
            for m in candidates(t).filter(|m| m.is_static() == is_static && m.decl.is_some_and(|d| node.contains(d))) {
                if let Some(name) = m.decl.and_then(Node::name).filter(|n| enabled(*n).warnings) {
                    let edits = default_init(ctx, m);
                    ctx.report_fix(
                        if m.flags.has(Flags::AUTO) || !m.is_property() { "CS8618" } else { "CS9264" },
                        name,
                        format!("Nothing gives `{}` a value, so it starts as null", m.name),
                        Safety::Suggestion,
                        edits,
                    );
                }
            }
        }
    }
    let file = ctx.file;
    let mut found: Vec<_> = flow.found.into_iter().collect();
    found.sort_unstable();
    for (start, end, id) in found {
        let text = file.slice(start..end);
        let short = if text.len() > 40 || text.contains('\n') { "This value" } else { "" };
        let subject = if short.is_empty() { format!("`{text}`") } else { short.to_string() };
        let message = match id {
            "CS8597" => format!("{subject} may be null when thrown"),
            "CS8602" => format!("{subject} may be null here"),
            "CS8603" => format!("{subject} may be null, but the result must not be"),
            "CS8604" => format!("{subject} may be null, but the parameter must not be"),
            "CS8605" => format!("{subject} may unbox null"),
            "CS8625" => "Null does not fit a type that excludes it".to_string(),
            "CS8629" => format!("{subject} may have no value"),
            _ => format!("{subject} may be null, but its target must not be"),
        };
        let target = root.walk().rev().find(|n| n.start() == start && n.end() == end);
        let edits = target
            .filter(|n| {
                matches!(id, "CS8600" | "CS8601" | "CS8602" | "CS8603" | "CS8604" | "CS8625")
                    && !n.is(Kind::Discard)
                    && !n.text().ends_with('!')
                    && !n.parent().is_some_and(|p| p.is(Kind::ForeachStatement))
                    && !n.ancestors().any(|a| a.is(Kind::Parameter))
                    && !rejects_null(model.ty(*n))
            })
            .map(|n| {
                let inner = n.unparen();
                let direct = inner.is(Kind::Identifier)
                    || inner.kind().is_literal()
                    || inner.is_any(&[
                        Kind::MemberAccessExpression,
                        Kind::InvocationExpression,
                        Kind::ElementAccessExpression,
                        Kind::ConditionalAccessExpression,
                    ]);
                let replaced = if direct { format!("{}!", inner.text()) } else { format!("({})!", inner.text()) };
                vec![replace(n, replaced)]
            })
            .unwrap_or_default();
        ctx.report_fix(id, start..end, message, Safety::Suggestion, edits);
    }
}

fn duties<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> Vec<Duty<'a>> {
    let mut found = Vec::new();
    for p in node.params() {
        let Some(l) = ctx.model.declared(p) else { continue };
        let Some(parameter) = ctx.model.member_at(node).and_then(|m| m.params.iter().find(|x| x.name == l.name)) else { continue };
        let slot = Slot { root: Root::Local(l), path: vec![] };
        // JetBrains has a `[NotNull]` too, which promises something else.
        let own = |a: &&Attr<'a>| a.is("NotNullAttribute") && a.ty.def().is_some_and(|d| d.namespace == "System.Diagnostics.CodeAnalysis");
        if parameter.attributes.iter().any(|a| own(&a)) {
            found.push(Duty { slot, when: None, ids: ("CS8777", "CS8762") });
        } else if let Some(value) = when(parameter.attributes, "NotNullWhenAttribute").filter(|_| parameter.flags.any(Flags::OUT | Flags::REF)).or_else(|| {
            // What must not be null in the other case.
            when(parameter.attributes, "MaybeNullWhenAttribute").filter(|_| parameter.flags.has(Flags::OUT) && rejects_null(parameter.ty)).map(|v| !v)
        }) {
            found.push(Duty { slot, when: Some(value), ids: ("CS8777", "CS8762") });
        }
    }
    let owner = if node.is(Kind::AccessorDeclaration) { node.parent().and_then(Node::parent).unwrap_or(node) } else { node };
    let Some(m) = ctx.model.member_at(owner) else { return found };
    for a in m.attributes() {
        let conditional = a.is("MemberNotNullWhenAttribute");
        if !conditional && !a.is("MemberNotNullAttribute") {
            continue;
        }
        let value = conditional.then(|| a.const_arg(0).and_then(Const::as_bool)).flatten();
        for name in a.args.iter().filter_map(|v| if let AttrValue::Const(Const::Str(s)) = v { Some(s) } else { None }) {
            if let Some(target) = m.container.members().named(name).iter().find(|x| x.is_field() || x.is_property()) {
                let root = if target.is_static() { Root::Static } else { Root::This };
                found.push(Duty { slot: Slot { root, path: vec![Step::Member(target)] }, when: value, ids: ("CS8774", "CS8775") });
            }
        }
    }
    found
}

/// `[MemberNotNull("name")]` with a name that is not a member.
fn unknown_member<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !node.name().is_some_and(|n| matches!(n.text().rsplit('.').next(), Some("MemberNotNull" | "MemberNotNullWhen"))) {
        return;
    }
    let Some(t) = ctx.model.enclosing_type(node) else { return };
    let names = node.walk().filter_map(|n| ctx.model.constant(n)).filter_map(Const::as_str);
    if names.into_iter().any(|n| !t.members().named(n).iter().any(|m| m.is_field() || m.is_property())) {
        ctx.report("CS8776", node, "The attribute names something that is no field or property here");
    }
}

/// The type `return` must match, without the task around it.
fn result_type<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> Option<Ty<'a>> {
    let owner = if node.is(Kind::AccessorDeclaration) {
        if !node.name().is_some_and(|n| n.is(Kind::KwGet)) {
            return None;
        }
        node.parent().and_then(Node::parent)?
    } else {
        node
    };
    let m = ctx.model.member_at(owner);
    if m.is_some_and(|m| {
        has(m.return_attributes(), "MaybeNullAttribute")
            || has(m.return_attributes(), "NotNullIfNotNullAttribute")
            || has(m.attributes(), "MaybeNullAttribute")
            || m.flags.has(Flags::ITERATOR)
    }) {
        return None;
    }
    let ty = m.map(|m| m.ty).or_else(|| owner.ty().map(|t| ctx.model.ty(t)))?;
    let ty = if m.is_some_and(|m| has(m.return_attributes(), "NotNullAttribute")) && ty.is_reference_type() {
        ty.with_ann(ctx.project.world, Ann::NotNull)
    } else {
        ty
    };
    if owner.has_modifier("async") { ty.args().first().copied() } else { Some(ty) }
}

/// Fields, auto-properties and events that must not be null but have no initializer.
fn candidates<'a>(t: cslint_lint::semantic::symbol::TypeRef<'a>) -> impl Iterator<Item = MemberRef<'a>> {
    t.members().all.iter().copied().filter(|m| {
        let stored = m.is_field() || m.is_property() && m.flags.has(Flags::AUTO) || m.kind == MemberKind::Event && m.flags.has(Flags::AUTO);
        let open = has(m.attributes(), "MaybeNullAttribute") || has(m.attributes(), "AllowNullAttribute") || has(m.attributes(), "NotNullAttribute");
        let Some(d) = m.decl.filter(|d| d.is_any(&[Kind::VariableDeclarator, Kind::PropertyDeclaration])) else { return false };
        (stored || m.is_property() && returns_backing_field(d))
            && !open
            && rejects_null(m.ty)
            && d.child(Field::Value).is_none()
            && !m.is_const()
            && !m.flags.any(Flags::REQUIRED | Flags::ABSTRACT | Flags::EXTERN | Flags::SYNTHESIZED)
    })
}

/// The getter hands out the `field` keyword as it is.
fn returns_backing_field<'a>(property: Node<'a>) -> bool {
    let mut accessors = property.child(Field::Accessors).into_iter().flat_map(|l| l.find_all(Kind::AccessorDeclaration));
    let body = property
        .find(Kind::ArrowExpressionClause)
        .or_else(|| accessors.find(|a| a.name().is_some_and(|n| n.is(Kind::KwGet))).and_then(|a| a.body().or_else(|| a.find(Kind::ArrowExpressionClause))));
    body.is_some_and(|b| {
        let value = if b.is(Kind::Block) {
            b.named().last().filter(|s| s.is(Kind::ReturnStatement)).and_then(Node::expr)
        } else {
            b.expr().or_else(|| b.first_named())
        };
        value.is_some_and(|v| v.unparen().is(Kind::Identifier) && v.unparen().text() == "field")
    })
}

fn uninitialized<'a>(ctx: &Ctx<'a, '_>, constructor: Node<'a>) -> Vec<MemberRef<'a>> {
    let is_static = constructor.has_modifier("static");
    let Some(t) = ctx.model.member_at(constructor).map(|m| m.container) else { return vec![] };
    candidates(t).filter(|m| m.is_static() == is_static).collect()
}

/// Overrides and implementations must accept and return what their contract does.
/// `= default!` for a member that would otherwise start as null.
fn default_init<'a>(ctx: &Ctx<'a, '_>, m: cslint_lint::semantic::symbol::MemberRef<'a>) -> Vec<cslint_lint::Edit> {
    let Some(decl) = m.decl.filter(|d| d.child(cslint_lint::syntax::Field::Value).is_none() && std::ptr::eq(d.file(), ctx.file)) else {
        return vec![];
    };
    if !cslint_rules_base::edits::can_initialize(m) {
        return vec![];
    }
    if m.is_field() {
        vec![cslint_lint::insert(decl.end(), " = default!")]
    } else if m.is_property() && decl.child(cslint_lint::syntax::Field::Accessors).is_some() {
        vec![cslint_lint::insert(decl.end(), " = default!;")]
    } else {
        vec![]
    }
}

fn contracts<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node) else { return };
    let Some(name) = node.name().or_else(|| node.children().find(|c| c.is(Kind::This))) else { return };
    if !ctx.model.nullable_at(name).warnings {
        return;
    }
    let overridden: Vec<_> = ctx.project.overridden(m).into_iter().collect();
    // Results and parameters, first for the outermost annotation and then for those inside the type.
    let (bases, ids) = if !overridden.is_empty() {
        (overridden, ["CS8764", "CS8765", "CS8609", "CS8610"])
    } else if m.explicit_interface.is_some() {
        (ctx.project.implemented(m), ["CS8768", "CS8769", "CS8616", "CS8617"])
    } else {
        (ctx.project.implemented(m), ["CS8766", "CS8767", "CS8613", "CS8614"])
    };
    let accessor = |kind: Kind| {
        let accessors = node.child(Field::Accessors).into_iter().flat_map(|l| l.find_all(Kind::AccessorDeclaration));
        accessors.filter_map(Node::name).find(|n| n.is(kind) || kind == Kind::KwSet && n.text() == "init")
    };
    let property = m.is_property() || node.is(Kind::IndexerDeclaration);
    let getter = if property {
        accessor(Kind::KwGet).or_else(|| node.find(Kind::ArrowExpressionClause).and_then(|a| a.expr().or_else(|| a.first_named())))
    } else {
        Some(name)
    };
    for b in bases {
        let result = b.map(b.member.ty);
        if let Some(at) = getter {
            if m.ty.ann == Ann::Nullable && m.ty.is_reference_type() && rejects_null(result) && !has(b.member.return_attributes(), "MaybeNullAttribute") {
                ctx.report(ids[0], at, format!("`{}` may return null where its contract does not", m.name));
                break;
            }
            if disagree(ctx.project, m.ty, result) {
                ctx.report(ids[2], at, format!("The result of `{}` and its contract disagree about null", m.name));
                break;
            }
        }
        if let Some(at) = accessor(Kind::KwSet).filter(|_| property) {
            if rejects_null(m.ty) && result.ann == Ann::Nullable && result.is_reference_type() && !has(m.attributes(), "AllowNullAttribute") {
                ctx.report(ids[1], at, format!("`{}` rejects null where its contract allows it", m.name));
                break;
            }
            if disagree(ctx.project, result, m.ty) {
                ctx.report(ids[3], at, format!("The value of `{}` and its contract disagree about null", m.name));
                break;
            }
        }
        let pairs: Vec<_> = m.params.iter().zip(b.member.params).map(|(own, base)| (own, base, b.map(base.ty))).collect();
        let stricter = pairs.iter().any(|(own, base, t)| {
            let out = base.flags.has(Flags::OUT);
            let accepts = rejects_null(own.ty) && t.ann == Ann::Nullable && t.is_reference_type() && !has(own.attributes, "AllowNullAttribute") && !out;
            let returns = out && own.ty.ann == Ann::Nullable && own.ty.is_reference_type() && rejects_null(*t) && !has(base.attributes, "MaybeNullAttribute");
            accepts || returns
        });
        let at = if property { getter.unwrap_or(name) } else { name };
        if stricter {
            ctx.report(ids[1], at, format!("`{}` rejects null where its contract allows it", m.name));
            break;
        }
        if pairs.iter().any(|(own, _, t)| disagree(ctx.project, *t, own.ty)) {
            ctx.report(ids[3], at, format!("The parameters of `{}` and its contract disagree about null", m.name));
            break;
        }
    }
}
