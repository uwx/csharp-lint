//! `PossibleInvalidCastException`: casts that the code before them rules out.
//!
//! What is known about a value is collected backwards from the cast: conditions around it, earlier type tests that
//! left the method, casts that already succeeded, and the assignment that gave the value.
use cslint_lint::semantic::bind::{LocalRef, Sym};
use cslint_lint::semantic::symbol::{Const, MemberRef};
use cslint_lint::semantic::ty::{Ty, TyKind};
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx};

pub const CHECKS: &[Check] = &[Check { ids: &["PossibleInvalidCastException"], kinds: &[Kind::CastExpression], run: cast }];

#[derive(Clone, Copy, PartialEq)]
enum Subject<'a> {
    Local(LocalRef<'a>),
    Field(MemberRef<'a>),
}

/// The value has one of the types, or none of them.
#[derive(Clone)]
enum Known<'a> {
    OneOf(Vec<Ty<'a>>),
    Not(Ty<'a>),
}

fn subject<'a>(ctx: &Ctx<'a, '_>, e: Node<'a>) -> Option<Subject<'a>> {
    let e = e.unparen();
    if let Some(l) = ctx.model.local(e) {
        return Some(Subject::Local(l));
    }
    let own = e.is(Kind::Identifier) || e.is(Kind::MemberAccessExpression) && e.expr().is_some_and(|r| r.is(Kind::This));
    ctx.model.member(e).filter(|m| own && m.is_field()).map(Subject::Field)
}

fn cast<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(e), Some(target)) = (node.expr(), node.ty().map(|t| ctx.model.ty(t))) else { return };
    let source = ctx.model.ty(e);
    if !target.is_known() || target.has_error() || target.is_type_param() || !(source.is_reference_type() || source.is_dynamic()) {
        return;
    }
    let Some(value) = subject(ctx, e) else { return };
    let impossible = known(ctx, node, value).iter().any(|k| match k {
        Known::OneOf(types) => !types.is_empty() && types.iter().all(|t| excludes(ctx, *t, target)),
        Known::Not(t) => t.same(target) || target.is_reference_type() && ctx.project.implicit(target, None, *t).is_some(),
    });
    if impossible {
        ctx.report("PossibleInvalidCastException", node, format!("The value is no `{}` here", target.display()));
    }
}

/// Whether no value of type `have` can be cast to `want`.
fn excludes<'a>(ctx: &Ctx<'a, '_>, have: Ty<'a>, want: Ty<'a>) -> bool {
    if !have.is_known() || have.has_error() || have.is_type_param() || have.same(want) || have.is_object() {
        return false;
    }
    if have.is_value_type() {
        // Unboxing wants the exact type; enums and their numbers are interchangeable.
        let plain = want.nullable_underlying().unwrap_or(want);
        let related = |a: Ty<'a>, b: Ty<'a>| a.is_enum() && (b.is_integral() || b.is_enum());
        return if plain.is_value_type() {
            !(plain.same(have) || related(plain, have) || related(have, plain))
        } else {
            ctx.project.implicit(have, None, want).is_none()
        };
    }
    if want.is_value_type() {
        let d = have.def();
        return d.is_none_or(|d| d.is_class() && !have.is_named("System", "ValueType", 0) && !have.is_named("System", "Enum", 0))
            || !ctx.project.all_interfaces(want).into_iter().any(|i| i.same(have));
    }
    if ctx.project.implicit(have, None, want).is_some() || ctx.project.implicit(want, None, have).is_some() {
        return false;
    }
    if let (Some(a), Some(b)) = (have.element(), want.element()) {
        return a.is_value_type() || b.is_value_type() || excludes(ctx, a, b);
    }
    let sealed = |t: Ty<'a>| t.element().is_some() || t.def().is_some_and(|d| d.is_sealed());
    match (have.is_interface(), want.is_interface()) {
        (false, false) => true,
        (true, true) => false,
        (false, true) => sealed(have),
        (true, false) => sealed(want),
    }
}

fn known<'a>(ctx: &Ctx<'a, '_>, at: Node<'a>, value: Subject<'a>) -> Vec<Known<'a>> {
    let mut out = Vec::new();
    // Types that assignments in earlier branches may have left behind.
    let mut maybe: Vec<Ty<'a>> = Vec::new();
    let mut inner = at;
    while let Some(outer) = inner.parent() {
        let condition = |truth: bool| outer.condition().filter(|c| *c != inner).map(|c| tested(ctx, c, value, truth)).unwrap_or_default();
        match outer.kind() {
            Kind::IfStatement | Kind::ConditionalExpression => match inner.field() {
                Field::Consequence => out.extend(condition(true)),
                Field::Alternative => out.extend(condition(false)),
                _ => {}
            },
            Kind::BinaryExpression if inner.field() == Field::Right && matches!(outer.op(), "&&" | "||") => {
                out.extend(outer.left().map(|l| tested(ctx, l, value, outer.op() == "&&")).unwrap_or_default());
            }
            Kind::SwitchSection => {
                let labels: Vec<Node<'a>> = outer.find_all(Kind::CaseLabel).collect();
                let governing = outer.parent().and_then(Node::expr);
                if let ([label], true) = (&labels[..], governing.and_then(|g| subject(ctx, g)) == Some(value)) {
                    let pattern = label.child(Field::Pattern).or_else(|| label.first_named());
                    out.extend(pattern.map(|p| matching(ctx, p, true)).unwrap_or_default());
                }
            }
            k if k.is_loop() => {
                if inner.field() == Field::Body && outer.is(Kind::WhileStatement) {
                    out.extend(condition(true));
                }
                if outer.walk().any(|n| assigns(ctx, n, value)) {
                    return out;
                }
            }
            Kind::Block => {
                let mut before = inner.prev_named();
                while let Some(s) = before {
                    if !step(ctx, s, value, &mut out, &mut maybe) {
                        return out;
                    }
                    before = s.prev_named();
                }
            }
            k if k.is_function_boundary() || k.is_lambda() || k.is_member_declaration() => break,
            _ => {}
        }
        inner = outer;
    }
    out
}

/// Takes in what a preceding statement says; `false` when nothing before it matters any more.
fn step<'a>(ctx: &Ctx<'a, '_>, s: Node<'a>, value: Subject<'a>, out: &mut Vec<Known<'a>>, maybe: &mut Vec<Ty<'a>>) -> bool {
    if let Subject::Field(_) = value {
        // Any call could change a field.
        if s.walk().any(|n| n.is_any(&[Kind::InvocationExpression, Kind::AssignmentExpression, Kind::AwaitExpression])) {
            return false;
        }
    }
    let mut whole = None;
    if let Subject::Local(l) = value {
        if s.is(Kind::LocalDeclarationStatement) && s.contains(l.decl) {
            whole = l.decl.child(Field::Value);
        } else if let Some(a) = s.expr().filter(|e| s.is(Kind::ExpressionStatement) && assigns(ctx, *e, value) && e.is(Kind::AssignmentExpression)) {
            whole = a.right().filter(|_| a.op() == "=");
        } else {
            for n in s.walk().filter(|n| assigns(ctx, *n, value)) {
                match n.right().filter(|_| n.is(Kind::AssignmentExpression) && n.op() == "=") {
                    Some(r) if origin(ctx, r).is_some() => maybe.extend(origin(ctx, r)),
                    _ => return false,
                }
            }
        }
    }
    if let Some(e) = whole {
        if let Some(ty) = origin(ctx, e) {
            maybe.push(ty);
            out.push(Known::OneOf(std::mem::take(maybe)));
        }
        return false;
    }
    // After an assignment in a branch, older tests no longer speak about the value.
    if !maybe.is_empty() {
        return true;
    }
    if s.is(Kind::IfStatement) && s.child(Field::Alternative).is_none() && s.child(Field::Consequence).is_some_and(leaves) {
        out.extend(s.condition().map(|c| tested(ctx, c, value, false)).unwrap_or_default());
    }
    if s.is_any(&[Kind::LocalDeclarationStatement, Kind::ExpressionStatement]) {
        let certain = |c: &Node<'a>| {
            !c.ancestors().take_while(|a| *a != s).any(|a| a.kind().is_lambda() || a.is(Kind::ConditionalExpression) || matches!(a.op(), "&&" | "||" | "??"))
        };
        for c in s.walk().filter(|n| n.is(Kind::CastExpression) && n.expr().and_then(|e| subject(ctx, e)) == Some(value)).filter(certain) {
            // A null reference passes every cast between reference types, but then nothing else is known either.
            out.extend(c.ty().map(|t| Known::OneOf(vec![ctx.model.ty(t)])));
        }
    }
    true
}

fn assigns<'a>(ctx: &Ctx<'a, '_>, n: Node<'a>, value: Subject<'a>) -> bool {
    let target = match n.kind() {
        Kind::AssignmentExpression => n.left(),
        Kind::Argument if n.has_modifier("ref") || n.has_modifier("out") => n.expr(),
        _ => None,
    };
    target.and_then(|t| subject(ctx, t)) == Some(value)
}

/// The type the value really has, as far as its expression shows.
fn origin<'a>(ctx: &Ctx<'a, '_>, e: Node<'a>) -> Option<Ty<'a>> {
    let e = e.unparen();
    if ctx.model.constant(e) == Some(&Const::Null) || e.is_any(&[Kind::CastExpression, Kind::AsExpression, Kind::ConditionalExpression]) {
        return None;
    }
    let ty = ctx.model.ty(e);
    (ty.is_known() && !ty.has_error() && !ty.is_object() && !ty.is_dynamic() && !ty.is_type_param()).then_some(ty)
}

fn leaves<'a>(s: Node<'a>) -> bool {
    match s.kind() {
        Kind::Block => s.last_named().is_some_and(leaves),
        k => matches!(k, Kind::ReturnStatement | Kind::ThrowStatement | Kind::ContinueStatement | Kind::BreakStatement),
    }
}

fn tested<'a>(ctx: &Ctx<'a, '_>, condition: Node<'a>, value: Subject<'a>, truth: bool) -> Vec<Known<'a>> {
    let c = condition.unparen();
    match c.kind() {
        Kind::PrefixUnaryExpression if c.op() == "!" => c.expr().map(|e| tested(ctx, e, value, !truth)).unwrap_or_default(),
        Kind::BinaryExpression if matches!(c.op(), "&&" | "||") => {
            // The other outcome could come from either side.
            if (c.op() == "&&") != truth {
                return Vec::new();
            }
            [c.left(), c.right()].into_iter().flatten().flat_map(|s| tested(ctx, s, value, truth)).collect()
        }
        Kind::BinaryExpression if matches!(c.op(), "==" | "!=") => {
            let (Some(l), Some(r)) = (c.left(), c.right()) else { return Vec::new() };
            if ctx.model.constant(r) != Some(&Const::Null) {
                return Vec::new();
            }
            // `var s = o as string; if (s != null)`
            let Some(local) = ctx.model.local(l) else { return Vec::new() };
            let Some(source) = local.decl.child(Field::Value).filter(|v| v.is(Kind::AsExpression)) else { return Vec::new() };
            let rewritten = ctx
                .model
                .nodes()
                .any(|(n, i)| i.sym == Sym::Local(local) && n.parent().is_some_and(|p| p.is(Kind::AssignmentExpression) && p.left() == Some(n)));
            if rewritten || source.expr().or_else(|| source.left()).and_then(|e| subject(ctx, e)) != Some(value) {
                return Vec::new();
            }
            let ty = source.ty().or_else(|| source.right()).map(|t| ctx.model.ty(t));
            ty.map(|t| if (c.op() == "!=") == truth { Known::OneOf(vec![t]) } else { Known::Not(t) }).into_iter().collect()
        }
        Kind::IsExpression | Kind::IsPatternExpression if c.expr().or_else(|| c.left()).and_then(|e| subject(ctx, e)) == Some(value) => {
            match (c.child(Field::Pattern), c.ty()) {
                (Some(p), _) => matching(ctx, p, truth),
                (None, Some(t)) => of(ctx.model.ty(t), truth),
                _ => Vec::new(),
            }
        }
        _ => Vec::new(),
    }
}

fn of<'a>(ty: Ty<'a>, truth: bool) -> Vec<Known<'a>> {
    if !ty.is_known() || ty.has_error() || matches!(ty.kind, TyKind::Param(_)) {
        return Vec::new();
    }
    vec![if truth { Known::OneOf(vec![ty]) } else { Known::Not(ty) }]
}

fn matching<'a>(ctx: &Ctx<'a, '_>, p: Node<'a>, truth: bool) -> Vec<Known<'a>> {
    match p.kind() {
        Kind::ParenthesizedPattern => p.first_named().map(|i| matching(ctx, i, truth)).unwrap_or_default(),
        Kind::NegatedPattern => p.first_named().map(|i| matching(ctx, i, !truth)).unwrap_or_default(),
        Kind::TypePattern | Kind::DeclarationPattern => {
            // Without its type a variable could still not match because of what follows it.
            p.ty().or_else(|| p.first_named()).map(|t| of(ctx.model.ty(t), truth)).unwrap_or_default()
        }
        Kind::RecursivePattern if truth => p.ty().map(|t| of(ctx.model.ty(t), true)).unwrap_or_default(),
        Kind::ConstantPattern => {
            let Some(e) = p.expr().or_else(|| p.first_named()) else { return Vec::new() };
            if ctx.model.is_type_name(e) {
                return of(ctx.model.ty(e), truth);
            }
            let null = ctx.model.constant(e).is_none_or(|c| *c == Const::Null);
            if truth && !null { of(ctx.model.ty(e), true) } else { Vec::new() }
        }
        Kind::OrPattern if truth => {
            let mut types = Vec::new();
            for side in p.named() {
                match &matching(ctx, side, true)[..] {
                    [Known::OneOf(t)] => types.extend(t.iter().copied()),
                    _ => return Vec::new(),
                }
            }
            vec![Known::OneOf(types)]
        }
        _ => Vec::new(),
    }
}
