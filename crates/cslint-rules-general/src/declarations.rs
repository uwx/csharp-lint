//! Declaration redundancies.
use cslint_lint::semantic::symbol::{Const, Special};
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx, Safety, delete};
use cslint_rules_base::statements::whole_lines;

pub const CHECKS: &[Check] = &[
    Check { ids: &["EmptyConstructor"], kinds: &[Kind::ConstructorDeclaration], run: empty_constructor },
    Check { ids: &["EmptyConstructor"], kinds: &[Kind::RecordDeclaration], run: empty_parameters },
    Check { ids: &["RedundantBaseConstructorCall"], kinds: &[Kind::ConstructorInitializer], run: base_call },
    Check { ids: &["EmptyDestructor", "CA1821"], kinds: &[Kind::DestructorDeclaration], run: empty_finalizer },
    Check { ids: &["EnumUnderlyingTypeIsInt"], kinds: &[Kind::EnumDeclaration], run: enum_int },
    Check { ids: &["RedundantDefaultMemberInitializer", "CA1805"], kinds: &[Kind::VariableDeclarator], run: default_initializer },
    Check { ids: &["EmptyNamespace"], kinds: &[Kind::NamespaceDeclaration], run: empty_namespace },
];

fn is_empty_body<'a>(node: Node<'a>) -> bool {
    node.body().is_some_and(|b| b.is(Kind::Block) && b.named().next().is_none() && !b.has_comments())
}

/// `record R();` says no more than `record R;`.
fn empty_parameters<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(list) = node.find(Kind::ParameterList).filter(|l| l.named().next().is_none()) else { return };
    let base_arguments = node.descendants().any(|n| n.is(Kind::PrimaryConstructorBaseType) && n.args().next().is_some());
    let other = ctx
        .model
        .type_at(node)
        .is_some_and(|t| t.is_struct() || t.members().named(".ctor").iter().any(|c| c.decl.is_some_and(|d| d.is(Kind::ConstructorDeclaration))));
    if !base_arguments && !other {
        ctx.report_fix("EmptyConstructor", list, "The compiler generates the same constructor", Safety::Safe, vec![delete(list.range())]);
    }
}

fn empty_constructor<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(member) = ctx.model.member_at(node) else { return };
    let bare = is_empty_body(node)
        && node.params().next().is_none()
        && node.child(Field::Initializer).is_none()
        && !node.has(Kind::AttributeList)
        && !node.has_modifier("static");
    // It must be the only constructor and as accessible as the implicit one.
    let owner = member.container;
    let only = owner.members().named(".ctor").len() == 1 && owner.is_class();
    let expected = if owner.is_abstract() { "protected" } else { "public" };
    if bare && only && node.has_modifier(expected) {
        ctx.report_fix("EmptyConstructor", node, "The compiler generates the same constructor", Safety::Safe, vec![delete(whole_lines(node))]);
    }
}

fn base_call<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !node.has(Kind::Base) || node.args().next().is_some() {
        return;
    }
    // `: base()` may pick an overload with optional or params arguments; it is still the implicit call.
    let start = node.prev_leaf().map_or(node.start(), Node::end);
    ctx.report_fix(
        "RedundantBaseConstructorCall",
        node,
        "The parameterless base constructor is called implicitly",
        Safety::Safe,
        vec![delete(start..node.end())],
    );
}

fn empty_finalizer<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if is_empty_body(node) {
        for id in ["EmptyDestructor", "CA1821"] {
            let at = node.name().unwrap_or(node);
            ctx.report_fix(id, at, "An empty finalizer only slows down garbage collection", Safety::Safe, vec![delete(whole_lines(node))]);
        }
    }
}

fn enum_int<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(list) = node.find(Kind::BaseList) else { return };
    if list.first_named().is_some_and(|t| ctx.model.ty(t).is(Special::Int32)) {
        let start = list.prev_leaf().map_or(list.start(), Node::end);
        ctx.report_fix("EnumUnderlyingTypeIsInt", list, "Enums use `int` by default", Safety::Safe, vec![delete(start..list.end())]);
    }
}

fn default_initializer<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(field) = node.parent().and_then(Node::parent).filter(|p| p.is(Kind::FieldDeclaration)) else { return };
    let (Some(value), Some(member)) = (node.child(Field::Value), ctx.model.member_at(node)) else { return };
    // Struct field initializers run only with explicit constructors; removing them changes meaning.
    // `= null!` documents late initialization.
    if value.is(Kind::PostfixUnaryExpression) {
        return;
    }
    if field.has_modifier("const") || !member.container.is_class() && !member.is_static() {
        return;
    }
    let ty = member.ty;
    let is_default = if value.is(Kind::DefaultExpression) {
        value.ty().is_none_or(|t| ctx.model.ty(t).same(ty))
    } else if value.is(Kind::ObjectCreationExpression) {
        // `new S()` is the default value unless `S` declares that constructor.
        let bare = value.args().next().is_none() && value.child(Field::Initializer).is_none();
        let declared = ctx.model.call(value).is_some_and(|c| c.decl.is_some());
        bare && ty.def().is_some_and(|d| d.is_struct()) && !declared && ctx.model.ty(value).same(ty)
    } else {
        match ctx.model.constant(value) {
            Some(Const::Null) => ty.is_reference_type() || ty.nullable_underlying().is_some(),
            Some(c) => ty.nullable_underlying().is_none() && (c.is_zero() && ty.is_numeric() || *c == Const::Bool(false) && ty.is_bool()),
            None => false,
        }
    };
    if let Some(name) = node.name().filter(|_| is_default) {
        // A constant nobody overwrites is better off as `const`, and that fix needs the value kept.
        let unassigned = ctx.usage.member(member).writes == 0;
        let constant = unassigned && ctx.model.constant(value).is_some();
        for id in ["RedundantDefaultMemberInitializer", "CA1805"].into_iter().skip(usize::from(constant)) {
            // Without any assignment left the compiler warns instead (CS0649).
            let edits = if unassigned { vec![] } else { vec![delete(name.end()..value.end())] };
            ctx.report_fix(id, value, "Fields already start with this value", Safety::Safe, edits);
        }
    }
}

fn empty_namespace<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.body().is_some_and(|b| b.named().next().is_none() && !b.has_comments()) {
        ctx.report_fix("EmptyNamespace", node, "The namespace declares nothing", Safety::Safe, vec![delete(whole_lines(node))]);
    }
}
