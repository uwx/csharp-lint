//! References that outlive what they refer to. In unsafe code the compiler only warns about them.
use super::compiler_signatures::{attribute_is, in_unsafe, is_reference_field};
use cslint_lint::semantic::bind::{LocalKind, LocalRef};
use cslint_lint::semantic::symbol::{Flags, MemberRef};
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx};

pub const CHECKS: &[Check] = &[
    Check { ids: &["CS9086"], kinds: &[Kind::ConditionalExpression], run: uneven_branches },
    Check { ids: &["CS9085", "CS9093"], kinds: &[Kind::AssignmentExpression], run: assigned_reference },
];

fn by_reference<'a>(l: LocalRef<'a>) -> bool {
    l.flags.any(Flags::REF | Flags::OUT | Flags::IN)
}

#[derive(Clone, Copy)]
enum Root<'a> {
    Local(LocalRef<'a>),
    /// `this` of a struct.
    This,
    Other,
}

/// The variable that a reference points into, and whether it points at a member of it.
fn root<'a>(ctx: &Ctx<'a, '_>, e: Node<'a>) -> (Root<'a>, bool) {
    let mut e = e.unparen();
    let mut member = false;
    while e.is(Kind::MemberAccessExpression) {
        let field = ctx.model.member(e).is_some_and(|m| m.is_field() && !m.is_static() && m.container.is_struct() && !is_reference(m));
        let Some(on) = e.expr().filter(|on| field && ctx.model.ty(*on).is_value_type()) else { return (Root::Other, member) };
        member = true;
        e = on.unparen();
    }
    if let Some(l) = ctx.model.local(e) {
        return (Root::Local(l), member);
    }
    let own = |m: MemberRef<'a>| m.is_field() && !m.is_static() && m.container.is_struct() && !is_reference(m);
    if e.is(Kind::This) && ctx.model.ty(e).is_value_type() || e.is(Kind::Identifier) && ctx.model.member(e).is_some_and(own) {
        return (Root::This, member);
    }
    (Root::Other, member)
}

/// `ref int R;`
fn is_reference<'a>(m: MemberRef<'a>) -> bool {
    m.decl.is_some_and(is_reference_field)
}

fn referenced<'a>(e: Node<'a>) -> Option<Node<'a>> {
    Some(e.unparen()).filter(|e| e.is(Kind::RefExpression)).and_then(|e| e.expr().or_else(|| e.first_named()))
}

/// Whether a reference must not leave the method.
fn stays<'a>(ctx: &Ctx<'a, '_>, e: Node<'a>, depth: u8) -> bool {
    let e = e.unparen();
    if e.is(Kind::ConditionalExpression) {
        return e.named().skip(1).any(|b| stays(ctx, referenced(b).unwrap_or(b), depth));
    }
    match root(ctx, e).0 {
        Root::Local(l) if by_reference(l) && l.is_parameter() => l.decl.has_modifier("scoped"),
        Root::Local(l) if by_reference(l) => depth < 8 && l.decl.child(Field::Value).and_then(referenced).is_some_and(|v| stays(ctx, v, depth + 1)),
        Root::Local(_) => true,
        Root::This => !shared_self(e),
        Root::Other => false,
    }
}

/// `[UnscopedRef]` lets references into the struct out.
fn shared_self<'a>(node: Node<'a>) -> bool {
    let marked = |n: Node<'a>| n.find_all(Kind::AttributeList).any(|l| l.find_all(Kind::Attribute).any(|a| attribute_is(a, "UnscopedRef")));
    node.ancestors().take_while(|a| !a.kind().is_type_declaration()).any(marked)
}

/// Reports a reference that leaves the method although its variable does not.
pub fn escape<'a>(ctx: &mut Ctx<'a, '_>, e: Node<'a>) {
    let e = e.unparen();
    if e.is(Kind::ConditionalExpression) {
        for branch in e.named().skip(1).collect::<Vec<_>>() {
            escape(ctx, referenced(branch).unwrap_or(branch));
        }
        return;
    }
    let (origin, member) = root(ctx, e);
    match origin {
        Root::This => {
            if !shared_self(e) {
                ctx.report("CS9084", e, "The struct may be gone when the reference is used");
            }
        }
        Root::Local(l) if by_reference(l) && l.is_parameter() => {
            if l.decl.has_modifier("scoped") {
                ctx.report(if member { "CS9090" } else { "CS9088" }, e, format!("`{}` is `scoped`, so nothing returned may refer to it", l.name));
            }
        }
        Root::Local(l) if by_reference(l) => {
            if stays(ctx, e, 0) {
                let id = if member { "CS9083" } else { "CS9082" };
                ctx.report(id, e, format!("`{}` refers to something that ends with the method", l.name));
            }
        }
        Root::Local(l) if l.is_parameter() => {
            let id = if member { "CS9089" } else { "CS9087" };
            ctx.report(id, e, format!("`{}` is a copy that ends with the method", l.name));
        }
        Root::Local(l) if l.kind == LocalKind::Local => {
            ctx.report(if member { "CS9092" } else { "CS9091" }, e, format!("`{}` ends with the method, the reference does not", l.name))
        }
        _ => {}
    }
}

/// `ref z ? ref a : ref b` where only one of the two may hold memory of this method.
fn uneven_branches<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let branches = [Field::Consequence, Field::Alternative].map(|f| node.child(f).and_then(referenced));
    let [Some(a), Some(b)] = branches else { return };
    let holds_memory = |e: Node<'a>| ctx.model.ty(e).def().is_some_and(|d| d.flags.has(Flags::REF_LIKE));
    if in_unsafe(node) && holds_memory(a) && confined(ctx, a, 0) != confined(ctx, b, 0) {
        ctx.report("CS9086", node, "One of the two may refer to something that ends with the method, the other may not");
    }
}

/// Whether the value of a variable refers to something that ends with the method.
fn confined<'a>(ctx: &Ctx<'a, '_>, e: Node<'a>, depth: u8) -> bool {
    let e = e.unparen();
    if e.is(Kind::StackallocExpression) {
        return true;
    }
    let Some(l) = ctx.model.local(e).filter(|_| depth < 8) else { return false };
    if l.is_parameter() {
        l.decl.has_modifier("scoped") && !by_reference(l)
    } else {
        l.decl.child(Field::Value).is_some_and(|v| confined(ctx, referenced(v).unwrap_or(v), depth + 1))
    }
}

/// What a variable of a `ref struct` type starts with does not tie it to the method.
fn leaves<'a>(l: LocalRef<'a>) -> bool {
    match l.decl.child(Field::Value).map(Node::unparen) {
        None => l.kind == LocalKind::Parameter || l.kind == LocalKind::Local,
        Some(v) => {
            v.is(Kind::DefaultExpression)
                || v.text() == "default"
                || v.is(Kind::ObjectCreationExpression) && !v.has(Kind::InitializerExpression) && v.args().next().is_none()
        }
    }
}

fn assigned_reference<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(left), Some(value)) = (node.left().map(Node::unparen), node.right().and_then(referenced)) else { return };
    if !in_unsafe(node) {
        return;
    }
    let field = left.is(Kind::MemberAccessExpression) && ctx.model.member(left).is_some_and(|m| m.is_field() && is_reference(m));
    let target = if field { left.expr() } else { Some(left) };
    let Some(target) = target.and_then(|t| ctx.model.local(t)) else { return };
    let outer = |l: LocalRef<'a>| l.is_parameter() && by_reference(l);
    let wide = if outer(target) {
        !target.decl.has_modifier("scoped") || field
    } else if field {
        leaves(target)
    } else {
        by_reference(target) && target.decl.child(Field::Value).and_then(referenced).is_some_and(|v| !stays(ctx, v, 0))
    };
    if !wide {
        return;
    }
    if stays(ctx, value, 0) {
        ctx.report("CS9085", node, "The variable outlives what it would refer to");
    } else if field && !target.flags.has(Flags::OUT) && matches!(root(ctx, value).0, Root::Local(l) if outer(l)) {
        ctx.report("CS9093", node, "This reference may only leave the method with `return`");
    }
}
