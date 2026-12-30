//! ReSharper rules about `JetBrains.Annotations`.
use cslint_lint::semantic::symbol::{Access, Attr, AttrValue, Const, MemberKind};
use cslint_lint::semantic::ty::Ty;
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx, Safety, delete, insert};
use cslint_rules_style::codestyle::is_captured_name_only;

const TYPES: &[Kind] = &[Kind::ClassDeclaration, Kind::StructDeclaration, Kind::InterfaceDeclaration, Kind::RecordDeclaration];

pub const CHECKS: &[Check] = &[
    Check { ids: &["CannotApplyEqualityOperatorToType"], kinds: &[Kind::BinaryExpression], run: equality },
    Check {
        ids: &[
            "ContainerAnnotationRedundancy",
            "InParameterWithMustDisposeResourceAttribute",
            "OutParameterWithHandlesResourceDisposalAttribute",
            "VoidMethodWithMustDisposeResourceAttribute",
            "VoidMethodWithMustUseReturnValueAttribute",
        ],
        kinds: &[Kind::Attribute],
        run: meaningless,
    },
    Check { ids: &["RequiredBaseTypesIsNotInherited"], kinds: TYPES, run: required_base },
    Check { ids: &["RequiredBaseTypesConflict", "RequiredBaseTypesDirectConflict", "UnsupportedRequiredBaseType"], kinds: TYPES, run: conflicting_bases },
    Check {
        ids: &["UnreachableSwitchArmDueToIntegerAnalysis", "UnreachableSwitchCaseDueToIntegerAnalysis"],
        kinds: &[Kind::SwitchExpression, Kind::SwitchStatement],
        run: impossible_arms,
    },
    Check { ids: &["EntityNameCapturedOnly.Global", "EntityNameCapturedOnly.Local"], kinds: &[Kind::CompilationUnit], run: only_named },
    Check { ids: &["RedundantScopedParameterModifier"], kinds: &[Kind::Parameter], run: scoped_out },
];

fn is_annotation<'a>(a: &Attr<'a>, name: &str) -> bool {
    a.ty.def().is_some_and(|d| d.namespace == "JetBrains.Annotations" && d.name == name)
}

/// Closed ranges a value is promised to stay in; empty without a promise.
pub fn promised_ranges<'a>(attributes: &[Attr<'a>]) -> Vec<(i128, i128)> {
    let mut out = Vec::new();
    for a in attributes {
        if is_annotation(a, "NonNegativeValueAttribute") {
            out.push((0, i128::MAX));
        } else if is_annotation(a, "ValueRangeAttribute") {
            let bound = |i| a.const_arg(i).and_then(Const::as_int);
            if let Some(from) = bound(0) {
                out.push((from, bound(1).unwrap_or(from)));
            }
        }
    }
    out
}

fn equality<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !matches!(node.op(), "==" | "!=") {
        return;
    }
    let (Some(l), Some(r)) = (node.left(), node.right()) else { return };
    if [l, r].iter().any(|e| ctx.model.constant(*e) == Some(&Const::Null)) {
        return;
    }
    for e in [l, r] {
        let ty = ctx.model.ty(e);
        let marked = |t: Ty<'a>| t.def().is_some_and(|d| d.attributes().iter().any(|a| is_annotation(a, "CannotApplyEqualityOperatorAttribute")));
        if !ty.is_type_param() && (ctx.project.base_chain(ty).any(marked) || ctx.project.all_interfaces(ty).into_iter().any(marked)) {
            let (negate, call) = if node.op() == "!=" { ("!", "object.Equals") } else { ("", "object.Equals") };
            let edits = vec![cslint_lint::replace(node, format!("{negate}{call}({}, {})", l.text(), r.text()))];
            let message = format!("Compare `{}` with `Equals`; its author ruled operators out", ty.display());
            ctx.report_fix("CannotApplyEqualityOperatorToType", e, message, Safety::Suggestion, edits);
        }
    }
}

fn is_container<'a>(ctx: &Ctx<'a, '_>, ty: Ty<'a>) -> bool {
    ty.element().is_some()
        || ty.is_type_param()
        || ty.is_named("System.Threading.Tasks", "Task", 1)
        || ty.is_named("System.Threading.Tasks", "ValueTask", 1)
        || ty.is_named("System", "Lazy", 1)
        || ty.is_named("System.Collections", "IEnumerable", 0)
        || ctx.project.implements(ty, "System.Collections", "IEnumerable", 0).is_some()
}

fn meaningless<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let ty = node.name().map_or_else(|| Ty::error(ctx.project.world), |n| ctx.model.ty(n));
    let Some(name) = ty.def().filter(|d| d.namespace == "JetBrains.Annotations").map(|d| d.name) else { return };
    let Some(owner) = node.parent().and_then(Node::parent) else { return };
    let written = if owner.is(Kind::FieldDeclaration) { owner.find(Kind::VariableDeclaration).and_then(Node::ty) } else { owner.ty() };
    let Some(annotated) = written.map(|t| ctx.model.ty(t)).filter(|t| t.is_known() && !t.has_error()) else { return };
    let method = owner.is_any(&[Kind::MethodDeclaration, Kind::LocalFunctionStatement]);
    match name {
        "ItemNotNullAttribute" | "ItemCanBeNullAttribute" if !is_container(ctx, annotated) => {
            let list = node.parent().filter(|l| l.find_all(Kind::Attribute).count() == 1);
            let edits = list.map(|l| delete(l.start()..l.next_leaf().map_or(l.end(), Node::start))).into_iter().collect();
            ctx.report_fix("ContainerAnnotationRedundancy", list.unwrap_or(node), format!("`{}` has no items", annotated.display()), Safety::Safe, edits);
        }
        "MustDisposeResourceAttribute" if owner.is(Kind::Parameter) && !["out", "ref", "in"].iter().any(|m| owner.has_modifier(m)) => {
            ctx.report("InParameterWithMustDisposeResourceAttribute", node, "The caller owns what it passes in; this only makes sense for results");
        }
        "HandlesResourceDisposalAttribute" if owner.is(Kind::Parameter) && owner.has_modifier("out") => {
            ctx.report("OutParameterWithHandlesResourceDisposalAttribute", node, "An `out` parameter brings nothing in that could be disposed");
        }
        "MustDisposeResourceAttribute" if method && annotated.is_void() => {
            ctx.report("VoidMethodWithMustDisposeResourceAttribute", node, "The method returns nothing to dispose");
        }
        "MustUseReturnValueAttribute" if method && annotated.is_void() => {
            ctx.report("VoidMethodWithMustUseReturnValueAttribute", node, "The method returns nothing to use");
        }
        _ => {}
    }
}

fn required_base<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(t), Some(name)) = (ctx.model.type_at(node), node.name()) else { return };
    if t.decls.get().and_then(|d| d.first()) != Some(&node) {
        return;
    }
    for a in t.attributes() {
        let Some(d) = a.ty.def() else { continue };
        if let Some(base) = cslint_rules_style::unity::required_base(d.namespace, d.name) {
            if !cslint_lint::unity::derives(ctx.project, t, "UnityEngine", base) {
                let end = node.find(Kind::BaseList).map_or(name.end(), Node::end);
                let start = name.prev_leaf().unwrap_or(name).start();
                ctx.report("RequiredBaseTypesIsNotInherited", start..end, format!("Unity only accepts this attribute on a `{base}`"));
            }
            continue;
        }
        for required in d.attributes().iter().filter(|r| is_annotation(r, "BaseTypeRequiredAttribute")) {
            let Some(AttrValue::Type(base)) = required.args.first() else { continue };
            let own = t.self_ty();
            let inherits =
                ctx.project.base_chain(own).any(|b| b.def() == base.def()) || ctx.project.all_interfaces(own).into_iter().any(|i| i.def() == base.def());
            if !inherits {
                let keyword = name.prev_leaf().unwrap_or(name);
                let end = node.find(Kind::BaseList).map_or(name.end(), Node::end);
                let message = format!("`{}` is meant for types derived from `{}`", d.name, base.display());
                let special = base.def().filter(|b| b.namespace == "System" && b.arity == 0 && matches!(b.name, "IDisposable" | "IAsyncDisposable"));
                let edits = special
                    .filter(|_| !t.is_interface() && !t.is_static() && !t.is_enum() && !t.is_delegate())
                    .and_then(|b| {
                        let has =
                            |n: &str| t.members().named(n).iter().any(|m| m.params.is_empty() && m.access == Access::Public && m.explicit_interface.is_none());
                        let method = match b.name {
                            "IDisposable" if !has("Dispose") => Some("public void Dispose() { }".to_string()),
                            "IAsyncDisposable" if !has("DisposeAsync") => {
                                Some("public System.Threading.Tasks.ValueTask DisposeAsync() => default;".to_string())
                            }
                            _ => None,
                        };
                        let base_text = cslint_rules_base::edits::spell_type(ctx, node, *base);
                        let mut edits = match node.find(Kind::BaseList) {
                            Some(list) => vec![insert(list.end(), format!(", {base_text}"))],
                            None => node
                                .child(Field::Parameters)
                                .or_else(|| node.child(Field::TypeParameters))
                                .or(Some(name))
                                .map(|at| vec![insert(at.end(), format!(" : {base_text}"))])
                                .unwrap_or_default(),
                        };
                        if edits.is_empty() {
                            return None;
                        }
                        if let Some(method) = method {
                            let added = cslint_rules_base::edits::new_members(ctx, node, &[method]);
                            if added.is_empty() {
                                return None;
                            }
                            edits.extend(added);
                        }
                        Some(edits)
                    })
                    .unwrap_or_default();
                ctx.report_fix("RequiredBaseTypesIsNotInherited", keyword.start()..end, message, Safety::Suggestion, edits);
            }
        }
    }
}

/// No class can derive from two unrelated classes.
fn conflicting_bases<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(t) = ctx.model.type_at(node).filter(|t| t.decls.get().and_then(|d| d.first()) == Some(&node)) else { return };
    let required = |a: &Attr<'a>| match a.args.first() {
        Some(AttrValue::Type(base)) if is_annotation(a, "BaseTypeRequiredAttribute") => Some(*base),
        _ => None,
    };
    let clash = |ctx: &Ctx<'a, '_>, a: Ty<'a>, b: Ty<'a>| {
        let class = |t: Ty<'a>| t.def().is_some_and(|d| d.is_class());
        class(a) && class(b) && !ctx.project.implicit_reference(a, b) && !ctx.project.implicit_reference(b, a)
    };
    let direct: Vec<(Node<'a>, Ty<'a>)> = t.attributes().iter().filter_map(|a| Some((a.decl?, required(a)?))).collect();
    for (at, base) in &direct {
        if base.def().is_some_and(|d| d.is_value_type()) {
            ctx.report("UnsupportedRequiredBaseType", *at, format!("Nothing can derive from `{}`", base.display()));
        }
        if let Some((_, other)) = direct.iter().find(|(_, other)| clash(ctx, *base, *other)) {
            ctx.report("RequiredBaseTypesDirectConflict", *at, format!("No type can derive from `{}` and `{}`", base.display(), other.display()));
        }
    }
    let inherited: Vec<(Node<'a>, Ty<'a>)> = t
        .attributes()
        .iter()
        .filter_map(|a| Some((a.decl?, a.ty.def()?)))
        .flat_map(|(at, d)| d.attributes().iter().filter_map(required).map(move |base| (at, base)))
        .collect();
    for (at, base) in &inherited {
        if let Some((_, other)) = inherited.iter().find(|(other_at, other)| other_at != at && clash(ctx, *base, *other)) {
            ctx.report("RequiredBaseTypesConflict", *at, format!("No type can derive from `{}` and `{}`", base.display(), other.display()));
        }
    }
}

/// The integers a pattern matches, when it is as simple as that.
fn matched<'a>(ctx: &Ctx<'a, '_>, p: Node<'a>) -> Option<(i128, i128)> {
    let number = |n: Node<'a>| ctx.model.constant(n).and_then(Const::as_int);
    match p.kind() {
        Kind::ConstantPattern => number(p.expr().or_else(|| p.first_named())?).map(|n| (n, n)),
        Kind::RelationalPattern => {
            let n = number(p.expr().or_else(|| p.last_named())?)?;
            Some(match p.first_leaf().text() {
                "<" => (i128::MIN, n - 1),
                "<=" => (i128::MIN, n),
                ">" => (n + 1, i128::MAX),
                _ => (n, i128::MAX),
            })
        }
        Kind::DiscardPattern => Some((i128::MIN, i128::MAX)),
        // A plain `case 1:` holds the value itself.
        k if k.is_expression() => number(p).map(|n| (n, n)),
        _ => None,
    }
}

fn impossible_arms<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(parameter) = node.expr().and_then(|e| ctx.model.local(e)).filter(|l| l.is_parameter()) else { return };
    let owner = ctx.model.enclosing_member(parameter.decl);
    let Some(param) = owner.and_then(|m| m.params.iter().find(|p| p.decl == Some(parameter.decl))) else { return };
    // What is left to match; every arm takes its part.
    let mut left = promised_ranges(param.attributes);
    if left.is_empty() {
        return;
    }
    // Patterns that cannot match any number are the compiler's business.
    let mut possible = vec![(i128::MIN, i128::MAX)];
    let labels = [Kind::SwitchExpressionArm, Kind::CaseLabel, Kind::DefaultLabel];
    for arm in node.walk().filter(|n| n.is_any(&labels) && n.ancestor(node.kind()) == Some(node)) {
        let pattern = arm.child(Field::Pattern).or_else(|| arm.first_named());
        let range = if arm.is(Kind::DefaultLabel) { Some((i128::MIN, i128::MAX)) } else { pattern.and_then(|p| matched(ctx, p)) };
        let Some((low, high)) = range else { continue };
        let fits = |ranges: &[(i128, i128)]| ranges.iter().any(|(a, b)| *a <= high && low <= *b);
        if !fits(&possible) {
            continue;
        }
        if !fits(&left) {
            let message = "The annotated range leaves nothing for this case";
            if node.is(Kind::SwitchExpression) {
                let arrow = arm.children().find(|c| c.text() == "=>").unwrap_or(arm);
                ctx.report("UnreachableSwitchArmDueToIntegerAnalysis", arm.start()..arrow.end(), message);
            } else {
                ctx.report("UnreachableSwitchCaseDueToIntegerAnalysis", arm, message);
            }
        }
        if arm.child(Field::Condition).is_none() {
            left = without(&left, low, high);
            possible = without(&possible, low, high);
        }
    }
}

/// What stays of the ranges when `low..=high` is taken out.
fn without(ranges: &[(i128, i128)], low: i128, high: i128) -> Vec<(i128, i128)> {
    let mut out = Vec::new();
    for &(a, b) in ranges {
        if a < low {
            out.push((a, b.min(low - 1)));
        }
        if high < b {
            out.push((a.max(high + 1), b));
        }
    }
    out
}

fn only_named<'a>(ctx: &mut Ctx<'a, '_>, _: Node<'a>) {
    let mut found = Vec::new();
    for l in ctx.model.locals() {
        if l.name == "_" || !is_captured_name_only(ctx, l) {
            continue;
        }
        let Some(name) = l.decl.name().or(Some(l.decl)) else { continue };
        let owner = l.function();
        if owner.is_some_and(|f| f.kind().is_type_declaration()) {
            continue;
        }
        let method = owner.filter(|f| l.is_parameter() && f.is(Kind::MethodDeclaration)).and_then(|f| ctx.model.member_at(f));
        if let Some(m) = method {
            let fixed = m.is_override() || m.is_abstract() || m.explicit_interface.is_some() || !ctx.project.implemented(m).is_empty();
            if fixed {
                continue;
            }
        }
        let global = method.is_some_and(|m| m.kind == MemberKind::Method && m.access.min(m.container.effective_access()) != Access::Private);
        found.push((name, l.name, global));
    }
    for (name, text, global) in found {
        let id = if global { "EntityNameCapturedOnly.Global" } else { "EntityNameCapturedOnly.Local" };
        ctx.report(id, name, format!("Only the name of `{text}` is used, never its value"));
    }
}

fn scoped_out<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if let Some(scoped) = node.modifiers().find(|m| m.text() == "scoped").filter(|_| node.has_modifier("out")) {
        let end = scoped.next_leaf().map_or(scoped.end(), Node::start);
        ctx.report_fix("RedundantScopedParameterModifier", scoped, "`out` parameters are always `scoped`", Safety::Safe, vec![delete(scoped.start()..end)]);
    }
}
