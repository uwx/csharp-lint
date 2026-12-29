//! Compiler warnings about attributes, constants and calls that are easy to get wrong.
use cslint_lint::semantic::bind::Sym;
use cslint_lint::semantic::relations::Found;
use cslint_lint::semantic::symbol::{Access, Attr, Const, Flags, MemberKind, MemberRef, Param, Special, TypeRef};
use cslint_lint::semantic::ty::{Ty, TyKind};
use cslint_lint::semantic::world::UsingTarget;
use cslint_lint::syntax::{Kind, Node};
use cslint_lint::usage::access_expression;
use cslint_lint::values::unset_outputs;
use cslint_lint::{Check, Ctx, Safety};
use cslint_rules_base::compiler::obsolete;
use cslint_rules_base::compiler_signatures::attribute_is;
use cslint_rules_base::nullable_types::{annotations_differ, loses};

pub const CHECKS: &[Check] = &[
    Check { ids: &["CS1956"], kinds: &[Kind::ClassDeclaration, Kind::RecordDeclaration], run: ambiguous_implementation },
    Check { ids: &["CS8824"], kinds: &[Kind::Parameter], run: null_output },
    Check { ids: &["CS0278", "CS0279", "CS0280"], kinds: &[Kind::ForeachStatement], run: enumerator },
    Check { ids: &["CS0684"], kinds: &[Kind::InterfaceDeclaration], run: co_class },
    Check { ids: &["CS1062", "CS1064"], kinds: &[Kind::InitializerExpression, Kind::CollectionExpression], run: obsolete_add },
    Check {
        ids: &["CS8305"],
        kinds: &[Kind::Identifier, Kind::GenericName, Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression],
        run: experimental,
    },
    Check { ids: &["CS8624"], kinds: &[Kind::Argument], run: output_argument },
    Check { ids: &["CS8778"], kinds: &[Kind::CastExpression], run: native_constant },
    Check { ids: &["CS8848", "CS8909", "CS8973"], kinds: &[Kind::BinaryExpression], run: operators },
    Check { ids: &["CS8973"], kinds: &[Kind::PrefixUnaryExpression], run: negated },
    Check { ids: &["CS8947", "CS8971", "CS9125"], kinds: &[Kind::Attribute], run: attributes },
    Check { ids: &["CS9042"], kinds: &[Kind::PropertyDeclaration, Kind::VariableDeclarator], run: obsolete_required },
    Check { ids: &["CS9209"], kinds: &[Kind::CollectionExpression], run: spread_to_span },
    Check { ids: &["CS9073"], kinds: &[Kind::CompilationUnit], run: delegate_target_scoped },
    Check { ids: &["CS9074"], kinds: &[Kind::MethodDeclaration], run: scoped_contracts },
];

/// `foreach` looks for `GetEnumerator` first and falls back to `IEnumerable`.
fn enumerator(ctx: &mut Ctx, node: Node) {
    if foreach_pattern_ambiguous(ctx, node) {
        return;
    }
    let Some(e) = node.expr().filter(|_| !node.has(Kind::KwAwait)) else { return };
    let ty = ctx.model.ty(e);
    let Some(t) = ty.def().filter(|t| t.is_source() && !t.is_interface()) else { return };
    if ctx.project.implements(ty, "System.Collections", "IEnumerable", 0).is_none() {
        return;
    }
    let named = t.members().named("GetEnumerator");
    let method = |m: &&MemberRef| m.is_method() && m.explicit_interface.is_none() && m.params.iter().all(|p| p.is_optional());
    if named.iter().any(|m| method(&m) && m.access == Access::Public && !m.is_static() && m.type_params.is_empty()) {
        return;
    }
    if named.iter().any(|m| method(&m) && !matches!(m.access, Access::Public | Access::Private | Access::Protected)) {
        ctx.report("CS0279", e, format!("`{}.GetEnumerator` is not public, so `foreach` uses the interface", t.name));
    } else if named.iter().any(|m| m.access == Access::Public && (m.is_field() || m.is_property() || method(&m) && !m.type_params.is_empty())) {
        ctx.report("CS0280", e, format!("`{}.GetEnumerator` has the wrong shape, so `foreach` uses the interface", t.name));
    }
}

fn takes_no_required(params: &[Param]) -> bool {
    params.iter().enumerate().all(|(i, p)| p.is_optional() || (i + 1 == params.len() && p.is_params()))
}

fn add_extension_type(project: &cslint_lint::semantic::world::Project, t: TypeRef, name: &str, out: &mut Vec<MemberRef>) {
    if !project.sees(t) {
        return;
    }
    for m in t.members().named(name) {
        if m.is_extension() && m.access != Access::Private && !out.iter().any(|x| std::ptr::eq(*x, *m)) {
            out.push(*m);
        }
    }
}

/// Extension methods named `name` that are in scope for `node`.
fn extension_candidates(ctx: &Ctx, node: Node, name: &str) -> Vec<MemberRef> {
    let project = ctx.project;
    let scopes = project.scopes_of(ctx.file);
    let mut out: Vec<MemberRef> = Vec::new();
    let mut index = Some(project.scope_at(node));
    while let Some(i) = index {
        let Some(scope) = scopes.get(i) else { break };
        let mut ns = scope.name;
        loop {
            for t in project.namespace(ns).into_iter().flat_map(|n| &n.extensions) {
                add_extension_type(project, t, name, &mut out);
            }
            if ns.is_empty() || scope.parent.is_some_and(|p| scopes[p].name == ns) {
                break;
            }
            ns = ns.rsplit_once('.').map_or("", |(o, _)| o);
        }
        let globals = if i == 0 { project.global_usings.get() } else { None };
        for u in scope.usings.get().into_iter().flatten().chain(globals.into_iter().flatten()).filter(|u| u.alias.is_none()) {
            match u.target {
                UsingTarget::Namespace(ns) => {
                    for t in project.namespace(ns).into_iter().flat_map(|n| &n.extensions) {
                        add_extension_type(project, t, name, &mut out);
                    }
                }
                UsingTarget::Type(t) => {
                    if let Some(d) = t.def() {
                        add_extension_type(project, d, name, &mut out);
                    }
                }
                UsingTarget::Unresolved => {}
            }
        }
        index = scope.parent;
    }
    out
}

fn extension_applies(ctx: &Ctx, ty: Ty, m: MemberRef) -> bool {
    if !m.is_method() || !m.is_extension() || m.flags.has(Flags::RECEIVER_STATIC) || !m.type_params.is_empty() {
        return false;
    }
    let Some((receiver, rest)) = m.params.split_first() else { return false };
    if receiver.ty.contains_param(&|_| true) || ctx.project.implicit(ty, None, receiver.ty).is_none() {
        return false;
    }
    takes_no_required(rest)
}

/// Several methods fit the collection pattern, so `foreach` cannot pick one.
fn foreach_pattern_ambiguous(ctx: &mut Ctx, node: Node) -> bool {
    let Some(e) = node.expr() else { return false };
    let ty = ctx.model.ty(e);
    if ty.has_error() {
        return false;
    }
    let asynchronous = node.has(Kind::KwAwait);
    let name = if asynchronous { "GetAsyncEnumerator" } else { "GetEnumerator" };
    let mut instance: Vec<MemberRef> = Vec::new();
    if ty.def().is_some() {
        for found in ctx.project.lookup(ty, name) {
            let m = found.member;
            if !m.is_method() || m.is_static() || m.explicit_interface.is_some() || !m.type_params.is_empty() || m.access == Access::Private {
                continue;
            }
            if !asynchronous && !m.params.is_empty() || !takes_no_required(m.params) {
                continue;
            }
            if !instance.iter().any(|x| std::ptr::eq(*x, m)) {
                instance.push(m);
            }
        }
    }
    let ambiguous = if instance.len() > 1 {
        Some(instance)
    } else if !instance.is_empty() {
        return false;
    } else {
        let enumerable = if asynchronous {
            ctx.project.implements(ty, "System.Collections.Generic", "IAsyncEnumerable", 1).is_some()
        } else {
            ctx.project.implements(ty, "System.Collections", "IEnumerable", 0).is_some()
                || ctx.project.implements(ty, "System.Collections.Generic", "IEnumerable", 1).is_some()
        };
        if enumerable {
            return false;
        }
        let applicable: Vec<MemberRef> = extension_candidates(ctx, node, name).into_iter().filter(|m| extension_applies(ctx, ty, m)).collect();
        (applicable.len() > 1).then_some(applicable)
    };
    let Some(candidates) = ambiguous else { return false };
    let show = |m: MemberRef| {
        let params: Vec<String> = m.params.iter().map(|p| p.ty.display()).collect();
        format!("`{}.{}({})`", m.container.name, m.name, params.join(", "))
    };
    ctx.report(
        "CS0278",
        e,
        format!("`{}` does not implement the collection pattern; {} is ambiguous with {}", ty.display(), show(candidates[0]), show(candidates[1])),
    );
    true
}

/// A generic base class whose methods become the same once its type parameters are filled in.
fn ambiguous_implementation(ctx: &mut Ctx, node: Node) {
    let Some(t) = ctx.model.type_at(node) else { return };
    let listed: Vec<(Node, Ty)> = node.find(Kind::BaseList).into_iter().flat_map(|l| l.named()).map(|n| (n, ctx.model.ty(n))).collect();
    let bases: Vec<Ty> = ctx.project.base_chain(t.self_ty()).skip(1).filter(|b| b.def().is_some_and(|d| d.arity > 0 && d.is_source())).collect();
    if bases.is_empty() {
        return;
    }
    let mut found = Vec::new();
    for &(at, listed) in listed.iter().filter(|(_, t)| t.is_interface()) {
        let ambiguous = std::iter::once(listed).chain(ctx.project.all_interfaces(listed)).any(|i| {
            let Some(d) = i.def() else { return false };
            d.members().all.iter().filter(|m| m.is_method()).any(|m| {
                if !t.members().named(m.name).is_empty() || t.members().all.iter().any(|x| x.explicit_interface.is_some() && x.name.ends_with(m.name)) {
                    return false;
                }
                let wanted = Found { member: m, owner: i };
                bases.iter().any(|b| {
                    let fits = |x: &&MemberRef| {
                        x.is_method()
                            && !x.is_static()
                            && x.access == Access::Public
                            && x.type_params.len() == m.type_params.len()
                            && same_types(Found { member: x, owner: *b }, wanted)
                    };
                    let all = b.def().map_or(&[][..], |d| d.members().named(m.name));
                    let mut candidates = all.iter().filter(fits);
                    let same_result = |x: MemberRef, y: MemberRef| result_of(b, x).same(result_of(b, y));
                    let implements = |x: &&MemberRef| {
                        let modes = x.params.iter().zip(m.params).all(|(p, q)| p.by_ref() == q.by_ref());
                        modes && Found { member: x, owner: *b }.map(x.ty).same(renamed(x, wanted))
                    };
                    let first = candidates.next();
                    let second = candidates.next();
                    first.zip(second).is_some_and(|(x, y)| same_result(x, y) && (implements(&x) || implements(&y)))
                })
            })
        });
        if ambiguous {
            found.push(at);
        }
    }
    for at in found {
        ctx.report("CS1956", at, "Several inherited methods fit a member of this interface; implement it here");
    }
}

fn result_of(owner: &Ty, m: MemberRef) -> Ty {
    Found { member: m, owner: *owner }.map(m.ty)
}

/// The result of the interface method in terms of the type parameters of the other method.
fn renamed(x: MemberRef, wanted: Found) -> Ty {
    wanted.map(wanted.member.ty).substitute(&|tp| {
        let i = wanted.member.type_params.iter().position(|p| *p == tp)?;
        x.type_params.get(i).map(|p| Ty::param(p))
    })
}

/// The same parameter types; `ref` and `out` are one to the runtime.
fn same_types(a: Found, b: Found) -> bool {
    let kind = |p: &Param| (p.by_ref(), p.flags.has(Flags::IN));
    a.member.params.len() == b.member.params.len()
        && a.member.params.iter().zip(b.member.params).all(|(p, q)| {
            let there = b.map(q.ty).substitute(&|tp| {
                let i = b.member.type_params.iter().position(|x| *x == tp)?;
                a.member.type_params.get(i).map(|x| Ty::param(x))
            });
            kind(p) == kind(q) && a.map(p.ty).same(there)
        })
}

/// `[NotNullIfNotNull(nameof(a))] out string? b`
fn null_output(ctx: &mut Ctx, node: Node) {
    if !(node.has_modifier("out") || node.has_modifier("ref")) || !ctx.model.nullable_at(node).warnings {
        return;
    }
    let promises = node.find_all(Kind::AttributeList).flat_map(|l| l.find_all(Kind::Attribute)).filter(|a| attribute_is(*a, "NotNullIfNotNull"));
    let names: Vec<&str> = promises.filter_map(|a| ctx.model.constant(a.args().next()?.expr()?)?.as_str()).collect();
    let Some(function) = node.parent().and_then(Node::parent).filter(|_| !names.is_empty()) else { return };
    let Some(target) = ctx.model.declared(node) else { return };
    for source in function.params().filter(|p| p.name().is_some_and(|n| names.contains(&n.text()))).collect::<Vec<_>>() {
        let Some(from) = ctx.model.declared(source) else { continue };
        for at in unset_outputs(ctx.model, function, from, target) {
            ctx.report("CS8824", at, format!("`{}` may be `null` here although `{}` is not", target.name, from.name));
        }
    }
}

fn co_class(ctx: &mut Ctx, node: Node) {
    let Some(t) = ctx.model.type_at(node) else { return };
    let interop = |name: &str| t.attributes().iter().find(|a| a.ty.def().is_some_and(|d| d.is_named("System.Runtime.InteropServices", name)));
    if let Some(at) = interop("CoClassAttribute").filter(|_| interop("ComImportAttribute").is_none()).and_then(|a| a.decl) {
        ctx.report("CS0684", at, "`[CoClass]` has no effect without `[ComImport]`");
    }
}

/// `new List { 1 }` calls `Add`.
fn obsolete_add(ctx: &mut Ctx, node: Node) {
    if node.named().any(|e| e.is(Kind::AssignmentExpression)) {
        return;
    }
    let ty = match node.parent() {
        _ if node.is(Kind::CollectionExpression) => ctx.model.converted(node),
        Some(p) if p.is(Kind::AssignmentExpression) => p.left().map_or_else(Ty::error, |l| ctx.model.ty(l)),
        Some(p) if p.is_any(&[Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression]) => {
            let own = ctx.model.ty(p);
            if own.is_known() { own } else { ctx.model.converted(p) }
        }
        _ => return,
    };
    let Some(t) = ty.def().filter(|t| t.is_source()) else { return };
    let adds = t.members().named("Add");
    if !adds.iter().any(|m| m.attribute("ObsoleteAttribute").is_some()) {
        return;
    }
    for e in node.named().collect::<Vec<_>>() {
        let values: Vec<Node> = if e.is(Kind::InitializerExpression) { e.named().collect() } else { vec![e] };
        let taken =
            |m: &MemberRef, test: &dyn Fn(Ty, Node) -> bool| m.params.len() == values.len() && m.params.iter().zip(&values).all(|(p, v)| test(p.ty, *v));
        let exact = |p: Ty, v: Node| p.same(ctx.model.ty(v).bare());
        let implicit = |p: Ty, v: Node| ctx.project.implicit(ctx.model.ty(v), ctx.model.constant(v), p).is_some();
        let mut fitting = adds.iter().filter(|m| taken(m, &implicit));
        let only = fitting.next().filter(|_| fitting.next().is_none());
        let Some(add) = adds.iter().find(|m| taken(m, &exact)).or(only) else { continue };
        if let Some(explained) = obsolete(add.attribute("ObsoleteAttribute")) {
            let edits = add
                .attributes()
                .iter()
                .find(|a| a.is("ObsoleteAttribute"))
                .and_then(|a| a.decl)
                .filter(|d| std::ptr::eq(d.file(), ctx.file))
                .map(|d| vec![cslint_rules_base::edits::without_attribute(d)])
                .unwrap_or_default();
            let id = if explained { "CS1062" } else { "CS1064" };
            ctx.report_fix(id, e, "The `Add` method that this calls is obsolete", Safety::Suggestion, edits);
        }
    }
}

fn experimental(ctx: &mut Ctx, node: Node) {
    let creation = node.is_any(&[Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression]);
    let marked = |attributes: &[Attr]| attributes.iter().any(|a| a.is("Windows.Foundation.Metadata.ExperimentalAttribute"));
    let found = match ctx.model.sym(node) {
        Sym::Type(t) if !creation => marked(t.attributes()),
        Sym::Member(m) if creation == (m.kind == MemberKind::Constructor) => m.kind != MemberKind::Event && marked(m.attributes()),
        _ => false,
    };
    if found {
        ctx.report("CS8305", access_expression(node), format!("`{}` may change or go away in later versions", node.text()));
    }
}

fn output_argument(ctx: &mut Ctx, node: Node) {
    if !node.has_modifier("out") || !ctx.model.nullable_at(node).warnings {
        return;
    }
    let Some(value) = node.expr() else { return };
    let Some(call) = node.parent().and_then(Node::parent) else { return };
    let Some(m) = ctx.model.call(call).filter(|m| m.type_params.is_empty()) else { return };
    let index = call.args().position(|a| a == node).unwrap_or(0);
    let parameter = match node.name() {
        Some(name) => m.params.iter().find(|p| p.name == name.text()),
        None => m.params.get(index),
    };
    if parameter.is_some_and(|p| !p.ty.contains_param(&|_| true) && differs(p.ty, ctx.model.ty(value))) {
        ctx.report("CS8624", value, "The variable and the parameter disagree about `null`");
    }
}

fn differs(a: Ty, b: Ty) -> bool {
    match (a.kind, b.kind) {
        (TyKind::Tuple(x, _), TyKind::Tuple(y, _)) => x.iter().zip(y).any(|(x, y)| loses(*x, *y) || loses(*y, *x) || differs(*x, *y)),
        _ => annotations_differ(a, b),
    }
}

/// Whether overflow is ignored on purpose.
fn unchecked(node: Node) -> bool {
    let nearest = node.ancestors().find(|a| a.is_any(&[Kind::CheckedExpression, Kind::CheckedStatement]));
    nearest.is_some_and(|a| a.first_leaf().text() == "unchecked")
}

/// The values that fit on every processor.
fn portable(ty: Ty) -> Option<std::ops::RangeInclusive<i128>> {
    match ty.special() {
        Special::IntPtr => Some(i32::MIN as i128..=i32::MAX as i128),
        Special::UIntPtr => Some(0..=u32::MAX as i128),
        _ => None,
    }
}

fn native_constant(ctx: &mut Ctx, node: Node) {
    let (Some(ty), Some(e)) = (node.ty(), node.expr()) else { return };
    let Some(range) = portable(ctx.model.ty(ty)) else { return };
    let value = ctx.model.constant(e).and_then(|c| match c {
        Const::Float(d) => Some(*d as i128),
        c => c.as_int(),
    });
    if value.is_some_and(|n| !range.contains(&n)) && !unchecked(node) {
        ctx.report("CS8778", node, "This does not fit into 32 bits, which is the size on some processors");
    }
}

fn operators(ctx: &mut Ctx, node: Node) {
    let (Some(left), Some(right)) = (node.left(), node.right()) else { return };
    if right.is(Kind::QueryExpression) {
        ctx.report("CS8848", right.first_leaf(), "Put parentheses around the query");
        return;
    }
    let (l, r) = (ctx.model.ty(left), ctx.model.ty(right));
    let function = |t: Ty| matches!(t.kind, TyKind::FnPointer(_));
    if function(l) && function(r) {
        if let Some(at) = node.operator() {
            ctx.report("CS8909", at, "Two pointers to one function may differ");
        }
        return;
    }
    let native = portable(l).filter(|_| l.same(r) || r.special().is_integral()).or_else(|| portable(r).filter(|_| l.special().is_integral()));
    let Some(range) = native else { return };
    let (Some(a), Some(b)) = (computed(ctx, left), computed(ctx, right)) else { return };
    let Some(result) = apply(node.op(), a, b) else { return };
    if !range.contains(&result) && !unchecked(node) {
        ctx.report("CS8973", node, "The result does not fit into 32 bits, which is the size on some processors");
    }
}

fn apply(op: &str, a: i128, b: i128) -> Option<i128> {
    match op {
        "+" => Some(a + b),
        "-" => Some(a - b),
        "*" => Some(a * b),
        _ => None,
    }
}

/// The result of an overflow is no constant, so the operator around it cannot be checked.
fn computed(ctx: &Ctx, e: Node) -> Option<i128> {
    let e = e.unparen();
    if let (Kind::BinaryExpression, Some(range)) = (e.kind(), portable(ctx.model.ty(e))) {
        let value = apply(e.op(), computed(ctx, e.left()?)?, computed(ctx, e.right()?)?)?;
        return range.contains(&value).then_some(value);
    }
    ctx.model.constant(e).and_then(Const::as_int)
}

fn negated(ctx: &mut Ctx, node: Node) {
    let Some(e) = node.expr().filter(|_| node.op() == "-") else { return };
    let Some(range) = portable(ctx.model.ty(e)) else { return };
    if ctx.model.constant(e).and_then(Const::as_int).is_some_and(|n| !range.contains(&-n)) && !unchecked(node) {
        ctx.report("CS8973", node, "The result does not fit into 32 bits, which is the size on some processors");
    }
}

fn attributes(ctx: &mut Ctx, node: Node) {
    if attribute_is(node, "MarshalAs") {
        let array = node.args().next().and_then(Node::expr).and_then(|e| ctx.model.constant(e)).and_then(Const::as_int) == Some(30);
        let sized = node.args().any(|a| a.text().trim_start().starts_with("SizeConst"));
        if array && !sized {
            ctx.report("CS9125", node, "The length of the array is missing; set `SizeConst`");
        }
        return;
    }
    if !attribute_is(node, "InterpolatedStringHandlerArgument") {
        return;
    }
    let Some(parameter) = node.ancestor(Kind::Parameter) else { return };
    let Some(owner) = parameter.parent().and_then(Node::parent) else { return };
    let text = |e: Node| ctx.model.constant(e).and_then(Const::as_str);
    let names: Vec<&str> = node.args().filter_map(Node::expr).filter_map(text).collect();
    if owner.params().skip_while(|p| *p != parameter).skip(1).any(|p| p.name().is_some_and(|n| names.contains(&n.text()))) {
        ctx.report("CS8947", node, "Callers have to name the arguments, as the handler needs a later one");
    }
    if owner.is(Kind::LambdaExpression) {
        ctx.report("CS8971", node, "This attribute does nothing on lambda expressions");
    }
}

fn obsolete_required(ctx: &mut Ctx, node: Node) {
    let declaration = if node.is(Kind::VariableDeclarator) { node.ancestor(Kind::FieldDeclaration) } else { Some(node) };
    if !declaration.is_some_and(|d| d.has_modifier("required")) {
        return;
    }
    let (Some(m), Some(name)) = (ctx.model.member_at(node), node.name()) else { return };
    let old = |attributes: &[Attr]| attributes.iter().any(|a| a.is("System.ObsoleteAttribute"));
    if !old(m.attributes()) || old(m.container.attributes()) {
        return;
    }
    let mut constructors = m.container.members().all.iter().filter(|c| c.kind == MemberKind::Constructor && c.decl.is_some()).peekable();
    if constructors.peek().is_none() || !constructors.all(|c| old(c.attributes())) {
        ctx.report("CS9042", name, format!("Everybody who creates a `{}` has to use this obsolete member", m.container.name));
    }
}

fn spread_to_span(ctx: &mut Ctx, node: Node) {
    let target = ctx.model.converted(node);
    let span = target.is_named("System", "Span", 1) || target.is_named("System", "ReadOnlySpan", 1);
    if span && node.has(Kind::SpreadElement) {
        ctx.report("CS9209", node, "This may allocate an array on the heap");
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scope {
    None,
    Value,
    Ref,
}

fn ref_like(ty: Ty) -> bool {
    ty.strip_nullable().def().is_some_and(|d| d.flags.has(Flags::REF_LIKE))
}

fn has_unscoped_param(p: &Param) -> bool {
    p.attributes.iter().any(|a| a.is("UnscopedRefAttribute"))
        || p.decl.is_some_and(|d| d.find_all(Kind::AttributeList).flat_map(|l| l.find_all(Kind::Attribute)).any(|a| attribute_is(a, "UnscopedRef")))
}

fn has_unscoped_node(node: Node) -> bool {
    node.find_all(Kind::AttributeList).flat_map(|l| l.find_all(Kind::Attribute)).any(|a| attribute_is(a, "UnscopedRef"))
}

fn param_scope(p: &Param, updated: bool) -> Scope {
    let scoped = p.flags.has(Flags::SCOPED) || p.decl.is_some_and(|d| d.has_modifier("scoped"));
    let mut scope = if scoped {
        if p.by_ref() { Scope::Ref } else { Scope::Value }
    } else if p.flags.has(Flags::OUT) && updated {
        Scope::Ref
    } else if p.is_params() && ref_like(p.ty) {
        Scope::Value
    } else {
        Scope::None
    };
    if has_unscoped_param(p) && updated && scope != Scope::None {
        scope = Scope::None;
    }
    scope
}

fn node_scope(node: Node, updated: bool) -> Scope {
    let by_ref = node.has_modifier("ref") || node.has_modifier("in") || node.has_modifier("out");
    let scoped = node.has_modifier("scoped");
    let mut scope = if scoped {
        if by_ref { Scope::Ref } else { Scope::Value }
    } else if node.has_modifier("out") && updated {
        Scope::Ref
    } else {
        Scope::None
    };
    if has_unscoped_node(node) && updated && scope != Scope::None {
        scope = Scope::None;
    }
    scope
}

fn scoped_mismatch(base: (Scope, bool), own: (Scope, bool)) -> bool {
    if base.0 == own.0 { base.1 != own.1 && own.1 } else { base.0 != Scope::None }
}

fn requires_scoped_check(updated: bool, params: &[Param], types: &[Ty], result: Ty, ref_return: bool) -> bool {
    if params.iter().zip(types).any(|(p, ty)| {
        let scope = param_scope(p, updated);
        ((scope == Scope::None && p.flags.has(Flags::REF)) || (scope == Scope::Ref && p.flags.has(Flags::OUT))) && ref_like(*ty)
    }) {
        return true;
    }
    let required = if ref_like(result) || ref_return {
        1
    } else if params.iter().zip(types).any(|(p, ty)| p.flags.any(Flags::REF | Flags::OUT) && ref_like(*ty)) {
        2
    } else {
        return false;
    };
    let ref_params = params.iter().filter(|p| p.by_ref()).count();
    ref_params >= required || params.iter().zip(types).any(|(p, ty)| !p.by_ref() && ref_like(*ty))
}

fn delegate_invoke(ctx: &Ctx, node: Node) -> Option<(MemberRef, Vec<Ty>)> {
    let TyKind::Named(d, args) = ctx.model.converted(node).kind else { return None };
    let invoke = d.invoke()?;
    let types = invoke.params.iter().map(|p| cslint_lint::semantic::relations::substitute(p.ty, d, args)).collect();
    Some((invoke, types))
}

/// A lambda or method group whose scoped parameters do not match the delegate.
fn delegate_target_scoped(ctx: &mut Ctx, root: Node) {
    if super::compiler_checks::supports_updated_escape_rules(ctx) {
        return;
    }
    let updated = false;
    let mut found = Vec::new();
    for n in root.walk() {
        if n.kind().is_lambda() {
            let Some((invoke, types)) = delegate_invoke(ctx, n) else { continue };
            let own: Vec<Node> = n.params().collect();
            if own.len() != invoke.params.len() || !requires_scoped_check(updated, invoke.params, &types, invoke.ty, invoke.flags.has(Flags::REF_RETURN)) {
                continue;
            }
            if own.iter().zip(invoke.params.iter()).any(|(param, base)| {
                scoped_mismatch((param_scope(base, updated), has_unscoped_param(base)), (node_scope(*param, updated), has_unscoped_node(*param)))
            }) {
                found.push(n);
            }
            continue;
        }
        if !n.is_any(&[Kind::Identifier, Kind::MemberAccessExpression]) {
            continue;
        }
        if n.parent().is_some_and(|p| p.is(Kind::MemberAccessExpression) && p.name() == Some(n) || p.is(Kind::InvocationExpression) && p.expr() == Some(n)) {
            continue;
        }
        let Some(m) = ctx.model.member(n).filter(|m| m.kind == MemberKind::Method && m.type_params.is_empty() && !m.is_extension()) else { continue };
        let Some((invoke, types)) = delegate_invoke(ctx, n) else { continue };
        if m.params.len() != invoke.params.len() || !requires_scoped_check(updated, invoke.params, &types, invoke.ty, invoke.flags.has(Flags::REF_RETURN)) {
            continue;
        }
        if m.params
            .iter()
            .zip(invoke.params.iter())
            .any(|(own, base)| scoped_mismatch((param_scope(base, updated), has_unscoped_param(base)), (param_scope(own, updated), has_unscoped_param(own))))
        {
            found.push(n);
        }
    }
    found.sort_by_key(|n| n.id());
    found.dedup_by_key(|n| n.id());
    for n in found {
        ctx.report("CS9073", n, "The `scoped` modifier of a parameter does not match the delegate target");
    }
}

/// An override or implementation whose scoped parameters do not match its contract.
fn scoped_contracts(ctx: &mut Ctx, node: Node) {
    if super::compiler_checks::supports_updated_escape_rules(ctx) {
        return;
    }
    let Some(m) = ctx.model.member_at(node).filter(|m| m.kind == MemberKind::Method) else { return };
    let updated = false;
    let overridden: Vec<_> = ctx.project.overridden(m).into_iter().collect();
    let bases = if !overridden.is_empty() { overridden } else { ctx.project.implemented(m) };
    for b in bases {
        let base = b.member;
        let types: Vec<Ty> = base.params.iter().map(|p| b.map(p.ty)).collect();
        if base.params.len() != m.params.len() || !requires_scoped_check(updated, base.params, &types, b.map(base.ty), base.flags.has(Flags::REF_RETURN)) {
            continue;
        }
        if m.params
            .iter()
            .zip(base.params.iter())
            .any(|(own, base)| scoped_mismatch((param_scope(base, updated), has_unscoped_param(base)), (param_scope(own, updated), has_unscoped_param(own))))
        {
            let at = m.params.iter().zip(base.params.iter()).find_map(|(own, base)| {
                scoped_mismatch((param_scope(base, updated), has_unscoped_param(base)), (param_scope(own, updated), has_unscoped_param(own)))
                    .then(|| own.decl.and_then(Node::name))
                    .flatten()
            });
            ctx.report(
                "CS9074",
                at.or_else(|| node.name()).unwrap_or(node),
                "The `scoped` modifier of a parameter does not match the overridden or implemented member",
            );
            break;
        }
    }
}
