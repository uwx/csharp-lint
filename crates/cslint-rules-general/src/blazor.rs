//! The analyzers that ship with Blazor.
use cslint_lint::semantic::symbol::{Access, AttrValue, Const, MemberRef, Special};
use cslint_lint::semantic::ty::Ty;
use cslint_lint::syntax::{Kind, Node};
use cslint_lint::{Check, Ctx, Safety, insert, replace};

pub const CHECKS: &[Check] = &[
    Check { ids: &["ASP0006"], kinds: &[Kind::InvocationExpression], run: sequence_numbers },
    Check { ids: &["BL0001", "BL0003", "BL0004", "BL0007", "BL0008", "BL0009"], kinds: &[Kind::PropertyDeclaration], run: component_parameter },
    Check { ids: &["BL0002"], kinds: &[Kind::ClassDeclaration], run: several_catch_alls },
    Check { ids: &["BL0005"], kinds: &[Kind::AssignmentExpression], run: outside_assignment },
    Check {
        ids: &["BL0006"],
        kinds: &[Kind::MethodDeclaration, Kind::PropertyDeclaration, Kind::FieldDeclaration, Kind::MemberAccessExpression],
        run: render_tree,
    },
];

const COMPONENTS: &str = "Microsoft.AspNetCore.Components";

fn attribute<'a>(m: MemberRef<'a>, name: &str) -> Option<&'a cslint_lint::semantic::symbol::Attr<'a>> {
    m.attributes().iter().find(|a| a.ty.def().is_some_and(|d| d.namespace == COMPONENTS && d.name == name))
}

fn takes_the_rest<'a>(m: MemberRef<'a>) -> bool {
    let set = attribute(m, "ParameterAttribute").and_then(|a| a.named_arg("CaptureUnmatchedValues"));
    matches!(set, Some(AttrValue::Const(Const::Bool(true))))
}

/// Blazor compares the numbers of two renderings, so they have to be the same each time.
fn sequence_numbers<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node).filter(|m| m.container.is_named("Microsoft.AspNetCore.Components.Rendering", "RenderTreeBuilder")) else { return };
    if m.params.first().is_none_or(|p| p.name != "sequence") {
        return;
    }
    let argument = node.args().enumerate().find(|(i, a)| a.name().map_or(*i == 0, |n| n.text() == "sequence")).map(|(_, a)| a);
    if let Some(a) = argument.filter(|a| !a.expr().is_some_and(|e| e.unparen().is(Kind::IntegerLiteral))) {
        ctx.report("ASP0006", a, "Write the number out; it has to stay with this line of code");
    }
}

fn component_parameter<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(name)) = (ctx.model.member_at(node), node.name()) else { return };
    if node.has(Kind::Eq) || node.expr().is_some() {
        for (id, attribute_name) in [("BL0008", "SupplyParameterFromFormAttribute"), ("BL0009", "PersistentStateAttribute")] {
            let value = node.expr().or_else(|| node.last_named());
            let empty = value.is_some_and(|v| v.is_any(&[Kind::NullLiteral, Kind::DefaultExpression]) || v.text() == "default");
            if attribute(m, attribute_name).is_some() && !empty {
                ctx.report(id, name, "The value from outside may be replaced by this initial value");
            }
        }
    }
    if attribute(m, "ParameterAttribute").is_none() {
        return;
    }
    if m.access != Access::Public {
        let modifiers: Vec<Node<'a>> = node.modifiers().filter(|w| matches!(w.text(), "private" | "protected" | "internal")).collect();
        let edits = match modifiers[..] {
            [only] => vec![replace(only, "public")],
            [] => node.ty().map(|t| insert(t.start(), "public ")).into_iter().collect(),
            _ => vec![],
        };
        ctx.report_fix("BL0004", name, format!("Blazor cannot set `{}` unless it is public", name.text()), Safety::Suggestion, edits);
    } else if m.setter.as_ref().is_none_or(|s| s.access != Access::Public) {
        ctx.report("BL0001", name, format!("Blazor cannot set `{}` without a public setter", name.text()));
    }
    if !stores_its_value(node) {
        ctx.report("BL0007", name, "Setting a parameter should only store the value; react to it in `OnParametersSet`");
    }
    if takes_the_rest(m) {
        let object = ctx.project.special(Special::Object);
        let dictionary = ctx
            .project
            .find_type("System.Collections.Generic", "Dictionary", 2)
            .map(|d| Ty::named(ctx.project.world, d, &[ctx.project.special(Special::String), object]));
        if dictionary.is_some_and(|d| !ctx.project.implicit_reference(d, m.ty.bare(ctx.project.world))) {
            ctx.report("BL0003", name, "Only a dictionary of `string` and `object` can take all other attributes");
        }
    }
}

/// `{ get; set; }`, or accessors that only read and write a field.
fn stores_its_value<'a>(node: Node<'a>) -> bool {
    let Some(list) = node.find(Kind::AccessorList).filter(|_| !node.has_modifier("abstract")) else { return false };
    let only = |a: Node<'a>| {
        let body = a.body().or_else(|| a.find(Kind::ArrowExpressionClause))?;
        let inner = if body.is(Kind::Block) {
            body.first_named().filter(|_| body.named().count() == 1)?.expr()?
        } else {
            body.expr().or_else(|| body.first_named()).unwrap_or(body)
        };
        Some(inner)
    };
    let accessors: Vec<Node<'a>> = list.named().collect();
    let plain = |a: &Node<'a>| {
        let auto = a.last_leaf().is(Kind::Semi) && a.body().is_none() && !a.has(Kind::ArrowExpressionClause);
        auto || only(*a).is_some_and(|e| match e.kind() {
            Kind::AssignmentExpression => e.op() == "=" && e.right().is_some_and(|r| r.text() == "value"),
            Kind::Identifier | Kind::MemberAccessExpression => true,
            k => k == Kind::FieldExpression,
        })
    };
    let reads = accessors.iter().any(|a| a.name().is_some_and(|n| n.text() == "get"));
    reads && accessors.iter().all(plain)
}

fn several_catch_alls<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(t), Some(name)) = (ctx.model.type_at(node), node.name()) else { return };
    if t.decls.get().and_then(|d| d.first()) == Some(&node) && t.members().all.iter().filter(|m| m.is_property() && takes_the_rest(m)).count() > 1 {
        ctx.report("BL0002", name, "Only one parameter can take all other attributes");
    }
}

fn outside_assignment<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(left) = node.left() else { return };
    let Some(m) = ctx.model.member(left).filter(|m| m.is_property() && attribute(m, "ParameterAttribute").is_some()) else { return };
    let component = |t: Ty<'a>| t.is_named(COMPONENTS, "IComponent", 0);
    if !ctx.project.all_interfaces(m.container.self_ty()).into_iter().any(component) {
        return;
    }
    let inside = ctx.model.enclosing_type(node).is_some_and(|t| ctx.project.base_chain(t.self_ty()).any(|b| b.def() == Some(m.container)));
    if !inside {
        ctx.report("BL0005", left, format!("The next rendering sets `{}` again; pass it as an attribute", m.name));
    }
}

/// The types of the render tree change without notice.
fn render_tree<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let internal = |t: Ty<'a>| t.def().is_some_and(|d| d.namespace == "Microsoft.AspNetCore.Components.RenderTree");
    const MESSAGE: &str = "These types belong to the inner workings of Blazor and may change";
    if node.is(Kind::MemberAccessExpression) {
        if ctx.model.member(node).is_some_and(|m| m.container.namespace == "Microsoft.AspNetCore.Components.RenderTree") {
            ctx.report("BL0006", node, MESSAGE);
        }
        return;
    }
    if node.is(Kind::FieldDeclaration) {
        for v in node.walk().filter(|n| n.is(Kind::VariableDeclarator)).collect::<Vec<_>>() {
            if ctx.model.member_at(v).is_some_and(|m| internal(m.ty)) {
                ctx.report("BL0006", v, MESSAGE);
            }
        }
        return;
    }
    let Some(m) = ctx.model.member_at(node) else { return };
    if internal(m.ty) || m.params.iter().any(|p| internal(p.ty)) {
        ctx.report("BL0006", node, MESSAGE);
    }
}
