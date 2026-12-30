//! The SDK's `CA` rules about collections, naming and ignored results.
use cslint_lint::semantic::bind::Sym;
use cslint_lint::semantic::symbol::{Access, Attr, AttrValue, Const, Flags, MemberKind, MemberRef, Special, TypeRef};
use cslint_lint::semantic::ty::{Ty, TyKind};
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx, Safety, delete, replace};
use rustc_hash::{FxHashMap, FxHashSet};

const TYPES: &[Kind] = &[Kind::ClassDeclaration, Kind::StructDeclaration, Kind::RecordDeclaration, Kind::InterfaceDeclaration, Kind::EnumDeclaration];

pub const CHECKS: &[Check] = &[
    Check { ids: &["CA1010", "CA1708"], kinds: TYPES, run: types },
    Check { ids: &["CA1708"], kinds: &[Kind::ParameterList, Kind::BracketedParameterList], run: parameter_names },
    Check { ids: &["CA2011"], kinds: &[Kind::PropertyDeclaration, Kind::IndexerDeclaration], run: property_setter },
    Check { ids: &["CA2015"], kinds: &[Kind::DestructorDeclaration], run: memory_manager_finalizer },
    Check { ids: &["CA1806"], kinds: &[Kind::ObjectCreationExpression], run: unused_instance },
    Check { ids: &["CA1806", "CA2009", "CA1514", "CA2013"], kinds: &[Kind::InvocationExpression], run: calls },
    Check { ids: &["CA2250"], kinds: &[Kind::IfStatement], run: cancellation_guard },
    Check { ids: &["CA2244"], kinds: &[Kind::InitializerExpression], run: duplicate_initializer },
    Check { ids: &["CA1505"], kinds: METRIC_DECLS, run: maintainability },
    Check { ids: &["CA1506"], kinds: METRIC_DECLS, run: coupling },
    Check { ids: &["PropertyNotResolved"], kinds: &[Kind::Attribute], run: property_not_resolved },
    Check { ids: &["SymbolFromNotCopiedLocallyReferenceUsedWarning"], kinds: &[Kind::CompilationUnit], run: not_copied_local },
    Check { ids: &["CA1509"], kinds: &[Kind::CompilationUnit], run: metrics_config },
];

const METRIC_DECLS: &[Kind] = &[
    Kind::ClassDeclaration,
    Kind::StructDeclaration,
    Kind::RecordDeclaration,
    Kind::InterfaceDeclaration,
    Kind::EnumDeclaration,
    Kind::DelegateDeclaration,
    Kind::MethodDeclaration,
    Kind::ConstructorDeclaration,
    Kind::OperatorDeclaration,
    Kind::ConversionOperatorDeclaration,
    Kind::PropertyDeclaration,
    Kind::IndexerDeclaration,
    Kind::EventDeclaration,
    Kind::VariableDeclarator,
];

/// The string argument of an attribute, by parameter name or position.
fn string_arg<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, named: Option<&str>, position: usize) -> Option<(Node<'a>, &'a str)> {
    let argument = match named {
        Some(name) => node.args().find(|a| a.name().is_some_and(|n| n.text() == name)),
        None => node.args().filter(|a| a.name().is_none()).nth(position),
    }?;
    let expr = argument.expr()?.unparen();
    let text = ctx.model.constant(expr).and_then(Const::as_str)?;
    expr.kind().is_string_literal().then_some((expr, text))
}

/// Whether `path` names a property reachable from `ty`, following dotted navigation properties.
fn resolves_property<'a>(ctx: &Ctx<'a, '_>, ty: Ty<'a>, path: &str) -> bool {
    let mut current = ty.strip_nullable();
    for part in path.split('.') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        if !current.is_known() || current.has_error() || current.def().is_none() {
            return true;
        }
        let found = ctx.project.base_chain(current).filter_map(Ty::def).flat_map(|d| d.members().named(part).iter().copied()).find(|m| m.is_property());
        let Some(member) = found else { return false };
        current = member.ty.strip_nullable();
        if let Some(element) = collection_element(current) {
            current = element;
        }
    }
    true
}

/// The element type of an array or common generic collection.
fn collection_element<'a>(ty: Ty<'a>) -> Option<Ty<'a>> {
    if let Some(element) = ty.element() {
        return Some(element.strip_nullable());
    }
    let def = ty.def()?;
    let collection = def.namespace == "System.Collections.Generic"
        && matches!(def.name, "List" | "IList" | "ICollection" | "IEnumerable" | "IReadOnlyList" | "IReadOnlyCollection" | "HashSet" | "ISet");
    if collection { ty.args().first().map(|t| t.strip_nullable()) } else { None }
}

fn has_member<'a>(ctx: &Ctx<'a, '_>, ty: Ty<'a>, name: &str, fields: bool) -> bool {
    if !ty.is_known() || ty.has_error() || ty.def().is_none() {
        return true;
    }
    ctx.project.base_chain(ty).filter_map(Ty::def).flat_map(|d| d.members().named(name).iter().copied()).any(|m| m.is_property() || fields && m.is_field())
}

fn owner_member<'a>(ctx: &Ctx<'a, '_>, owner: Node<'a>) -> Option<MemberRef<'a>> {
    if owner.is(Kind::PropertyDeclaration) {
        return ctx.model.member_at(owner);
    }
    if owner.is(Kind::FieldDeclaration) {
        return owner.walk().find(|n| n.is(Kind::VariableDeclarator)).and_then(|v| ctx.model.member_at(v));
    }
    None
}

fn property_not_resolved<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(d) = node.name().and_then(|n| ctx.model.ty(n).def()) else { return };
    let Some(owner) = node.parent().and_then(Node::parent) else { return };
    let mut found: Option<(Node<'a>, String)> = None;
    match (d.namespace, d.name) {
        ("System.ComponentModel.DataAnnotations", "CompareAttribute") => {
            if !matches!(owner.kind(), Kind::PropertyDeclaration | Kind::FieldDeclaration) {
                return;
            }
            let Some((at, value)) = string_arg(ctx, node, None, 0) else { return };
            let Some(ty) = ctx.model.enclosing_type(node) else { return };
            if !resolves_property(ctx, ty.self_ty(), value) {
                found = Some((at, format!("`{value}` is not a property of `{}`", ty.name)));
            }
        }
        ("System.ComponentModel.DataAnnotations.Schema", "ForeignKeyAttribute") => {
            if !matches!(owner.kind(), Kind::PropertyDeclaration | Kind::FieldDeclaration) {
                return;
            }
            let Some((at, value)) = string_arg(ctx, node, None, 0) else { return };
            let Some(ty) = ctx.model.enclosing_type(node) else { return };
            if !resolves_property(ctx, ty.self_ty(), value) {
                found = Some((at, format!("`{value}` is not a property of `{}`", ty.name)));
            }
        }
        ("System.ComponentModel.DataAnnotations.Schema", "InversePropertyAttribute") => {
            if !matches!(owner.kind(), Kind::PropertyDeclaration | Kind::FieldDeclaration) {
                return;
            }
            let Some((at, value)) = string_arg(ctx, node, None, 0) else { return };
            let Some(member) = owner_member(ctx, owner) else { return };
            let ty = member.ty.strip_nullable();
            let related = collection_element(ty).unwrap_or(ty);
            if !resolves_property(ctx, related, value) {
                let name = related.def().map_or("this type", |d| d.name);
                found = Some((at, format!("`{value}` is not a property of `{name}`")));
            }
        }
        ("Microsoft.AspNetCore.Mvc", "RemoteAttribute") | ("System.Web.Mvc", "RemoteAttribute") => {
            if !matches!(owner.kind(), Kind::PropertyDeclaration | Kind::FieldDeclaration) {
                return;
            }
            let Some((at, value)) = string_arg(ctx, node, Some("AdditionalFields"), usize::MAX) else { return };
            let Some(ty) = ctx.model.enclosing_type(node) else { return };
            if let Some(missing) = value.split(',').map(str::trim).find(|p| !p.is_empty() && !resolves_property(ctx, ty.self_ty(), p)) {
                found = Some((at, format!("`{missing}` is not a property of `{}`", ty.name)));
            }
        }
        ("Microsoft.AspNetCore.Mvc", "BindAttribute") | ("System.Web.Mvc", "BindAttribute") => {
            let Some((at, value)) = string_arg(ctx, node, Some("Include"), 0) else { return };
            let ty = if owner.is(Kind::Parameter) {
                owner.ty().map(|t| ctx.model.ty(t))
            } else if owner.kind().is_type_declaration() {
                ctx.model.type_at(owner).map(|t| t.self_ty())
            } else {
                None
            };
            let Some(ty) = ty else { return };
            if let Some(missing) = value.split(',').map(str::trim).find(|p| !p.is_empty() && !resolves_property(ctx, ty, p)) {
                found = Some((at, format!("`{missing}` is not a property of this model")));
            }
        }
        ("System.Windows.Markup", "ContentPropertyAttribute") => {
            if !owner.kind().is_type_declaration() {
                return;
            }
            let Some((at, value)) = string_arg(ctx, node, None, 0) else { return };
            let Some(ty) = ctx.model.type_at(owner) else { return };
            if !has_member(ctx, ty.self_ty(), value, true) {
                found = Some((at, format!("`{value}` is not a property of `{}`", ty.name)));
            }
        }
        ("System.ComponentModel", "DefaultPropertyAttribute") => {
            if !owner.kind().is_type_declaration() {
                return;
            }
            let Some((at, value)) = string_arg(ctx, node, None, 0) else { return };
            let Some(ty) = ctx.model.type_at(owner) else { return };
            if !has_member(ctx, ty.self_ty(), value, false) {
                found = Some((at, format!("`{value}` is not a property of `{}`", ty.name)));
            }
        }
        _ => {}
    }
    if let Some((at, message)) = found {
        ctx.report("PropertyNotResolved", at, message);
    }
}

/// Names that differ from an earlier one only by case, one per group.
fn case_clashes<'a>(names: impl Iterator<Item = &'a str>) -> usize {
    let mut groups: FxHashMap<String, Vec<&'a str>> = FxHashMap::default();
    for name in names {
        let group = groups.entry(name.to_lowercase()).or_default();
        if !group.contains(&name) {
            group.push(name);
        }
    }
    groups.values().filter(|g| g.len() > 1).count()
}

fn types<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(t), Some(name)) = (ctx.model.type_at(node), node.name()) else { return };
    if t.decls.get().and_then(|d| d.first()) != Some(&node) || !t.is_externally_visible() {
        return;
    }
    let me = t.self_ty();
    let implements = |ns: &str, n: &str, arity: usize| ctx.project.implements(me, ns, n, arity).is_some();
    let missing =
        ["ICollection", "IEnumerable"].into_iter().find(|i| implements("System.Collections", i, 0) && !implements("System.Collections.Generic", i, 1));
    if let Some(i) = missing {
        ctx.report("CA1010", name, format!("`{}` implements non-generic `{i}`; implement `{i}<T>`", t.name));
    }
    let members = t.members().all.iter().filter(|m| {
        m.access != Access::Private
            && matches!(m.kind, MemberKind::Field | MemberKind::EnumMember | MemberKind::Property | MemberKind::Event | MemberKind::Method)
    });
    let nested = t.nested().iter().filter(|n| n.access != Access::Private).map(|n| n.name);
    for _ in 0..case_clashes(members.map(|m| m.name).chain(nested)) {
        ctx.report("CA1708", name, format!("`{}` has members that differ only by case", t.name));
    }
}

fn parameter_names<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(owner) = node.parent().filter(|p| p.is_any(&[Kind::MethodDeclaration, Kind::ConstructorDeclaration, Kind::IndexerDeclaration])) else { return };
    if !ctx.model.enclosing_type(node).is_some_and(|t| t.is_externally_visible()) {
        return;
    }
    if case_clashes(node.find_all(Kind::Parameter).filter_map(Node::name).map(Node::text)) > 0 {
        let at = owner.name().or_else(|| owner.children().find(|c| c.text() == "this")).unwrap_or(node);
        ctx.report("CA1708", at, "Parameters have names that differ only by case");
    }
}

fn property_setter<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node).filter(|m| !m.is_static()) else { return };
    let setter = node
        .child(Field::Accessors)
        .into_iter()
        .flat_map(|l| l.find_all(Kind::AccessorDeclaration))
        .find(|a| a.name().is_some_and(|n| matches!(n.text(), "set" | "init")));
    let Some(body) = setter.and_then(|s| s.body().or_else(|| s.find(Kind::ArrowExpressionClause))) else { return };
    for a in body.walk().filter(|n| n.is(Kind::AssignmentExpression) && n.op() == "=") {
        // `new T { P = value }` sets the property of another instance.
        let Some(l) = a.left().filter(|_| !a.parent().is_some_and(|p| p.is(Kind::InitializerExpression))) else { continue };
        let own =
            l.is(Kind::Identifier) || l.is_any(&[Kind::MemberAccessExpression, Kind::ElementAccessExpression]) && l.expr().is_some_and(|e| e.is(Kind::This));
        if own && ctx.model.member(l) == Some(m) {
            ctx.report("CA2011", l, "This assignment calls the setter it is in");
        }
    }
}

fn memory_manager_finalizer<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(t) = ctx.model.enclosing_type(node) else { return };
    let manager = ctx.project.base_chain(t.self_ty()).skip(1).filter_map(Ty::def).any(|b| b.is_named("System.Buffers", "MemoryManager") && b.arity == 1);
    if manager {
        if let Some(name) = node.name() {
            ctx.report("CA2015", name, format!("A finalizer on `{}` may free memory still in use", t.name));
        }
    }
}

/// `_ = value` gives the value no type to convert to.
pub fn is_discard_assignment<'a>(ctx: &Ctx<'a, '_>, assignment: Node<'a>) -> bool {
    assignment.is(Kind::AssignmentExpression) && assignment.left().is_some_and(|l| l.text() == "_" && ctx.model.sym(l) == Sym::None)
}

/// The value of an expression goes nowhere, so that it has to stay a call or a creation.
pub fn is_discarded<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> bool {
    let Some(parent) = node.parent() else { return false };
    match parent.kind() {
        Kind::ExpressionStatement => true,
        Kind::ForStatement => parent.condition() != Some(node),
        Kind::ArrowExpressionClause => parent.parent().and_then(Node::ty).is_some_and(|t| ctx.model.ty(t).is_void()),
        Kind::LambdaExpression => ctx.model.converted(parent).def().and_then(|d| d.invoke()).is_some_and(|m| m.ty.is_void()),
        _ => false,
    }
}

fn unused_instance<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if is_discarded(ctx, node) {
        ctx.report("CA1806", node, "This creates an object that nothing uses");
    }
}

fn calls<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    let args: Vec<Node<'a>> = node.args().filter_map(Node::expr).collect();
    if let Some(name) = immutable_pair(m.name).filter(|_| m.container.namespace == "System.Collections.Immutable") {
        let arity = usize::from(name.ends_with("Dictionary")) + 1;
        let same = |n: Node<'a>| ctx.model.ty(n).def().is_some_and(|d| d.namespace == "System.Collections.Immutable" && d.name == name && d.arity == arity);
        // A comparer or a selector makes it a different collection.
        let source = match args[..] {
            [] => node.expr().filter(|c| c.is(Kind::MemberAccessExpression)).and_then(Node::expr),
            [only] if node.expr().and_then(Node::expr).is_some_and(|r| matches!(ctx.model.sym(r), Sym::Type(_))) => Some(only),
            _ => None,
        };
        if source.is_some_and(same) {
            let edits = source.map(|s| super::edits::replace_operation(node, s.text())).into_iter().collect();
            ctx.report_fix("CA2009", node, format!("The source of `{}` already is `{name}`", m.name), Safety::Safe, edits);
        }
    }
    if m.params.len() == 2 && matches!(m.name, "Substring" | "Slice") && m.container.namespace == "System" {
        redundant_length(ctx, node);
    }
    if m.is("System", "Object", "ReferenceEquals") {
        for a in args {
            let mut a = a.unparen();
            // Boxing by hand changes nothing.
            if a.is_any(&[Kind::CastExpression, Kind::AsExpression]) && ctx.model.ty(a).is(Special::Object) {
                a = a.expr().or_else(|| a.left()).unwrap_or(a).unparen();
            }
            if ctx.model.ty(a).is_value_type() {
                ctx.report("CA2013", a, "Boxing gives a value type a new reference, so this is always false");
            }
        }
    }
    const STRINGS: &[&str] = &[
        "Clone",
        "Concat",
        "Copy",
        "Format",
        "Insert",
        "Join",
        "Normalize",
        "PadLeft",
        "PadRight",
        "Remove",
        "Replace",
        "Split",
        "Substring",
        "ToLower",
        "ToLowerInvariant",
        "ToUpper",
        "ToUpperInvariant",
        "Trim",
        "TrimEnd",
        "TrimStart",
    ];
    let pure = m.container.special == Special::String && STRINGS.contains(&m.name)
        || m.container.namespace == "System.Linq" && matches!(m.container.name, "Enumerable" | "Queryable");
    let parse = m.name.starts_with("TryParse") && m.ty.is_bool() && m.params.get(1).is_some_and(|p| p.flags.has(Flags::OUT));
    // Native functions return their error codes, unless the runtime turns them into exceptions.
    let native = m.ty.is(Special::Int32) && m.attribute("DllImportAttribute").is_some();
    if (pure || parse || native) && is_discarded(ctx, node) {
        ctx.report("CA1806", node, format!("The result of `{}` is not used", m.name));
    }
}

/// A sum of variables and numbers: the coefficient of each variable, and the constant under `""`.
type Sum<'a> = FxHashMap<&'a str, i64>;

fn add_terms<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, sign: i64, sum: &mut Sum<'a>) -> bool {
    let node = node.unparen();
    if let Some(v) = ctx.model.constant(node).and_then(Const::as_int).and_then(|v| i64::try_from(v).ok()) {
        *sum.entry("").or_default() += sign * v;
        return true;
    }
    match node.kind() {
        Kind::BinaryExpression if matches!(node.op(), "+" | "-") => {
            let (Some(l), Some(r)) = (node.left(), node.right()) else { return false };
            add_terms(ctx, l, sign, sum) && add_terms(ctx, r, if node.op() == "-" { -sign } else { sign }, sum)
        }
        Kind::PrefixUnaryExpression if node.op() == "-" => node.expr().is_some_and(|e| add_terms(ctx, e, -sign, sum)),
        _ => match variable(ctx, node) {
            Some(name) => {
                *sum.entry(name).or_default() += sign;
                true
            }
            None => false,
        },
    }
}

/// A local, a parameter, or a field of one: reading it twice gives the same value.
fn variable<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> Option<&'a str> {
    let mut at = node;
    loop {
        if ctx.model.local(at).is_none() && !at.is(Kind::This) && !ctx.model.member(at).is_some_and(|m| m.kind == MemberKind::Field) {
            return None;
        }
        if !at.is(Kind::MemberAccessExpression) {
            break;
        }
        at = at.expr()?;
        if matches!(ctx.model.sym(at), Sym::Type(_)) {
            break;
        }
    }
    let text = node.text();
    Some(text.strip_prefix("this.").unwrap_or(text))
}

/// `s.Substring(n, s.Length - n)`
fn redundant_length<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(receiver) = node.expr().filter(|c| c.is(Kind::MemberAccessExpression)).and_then(Node::expr).map(Node::unparen) else { return };
    let literal = receiver.is(Kind::StringLiteral).then(|| receiver.text());
    let Some(source) = literal.or_else(|| variable(ctx, receiver)) else { return };
    let args: Vec<Node<'a>> = node.args().collect();
    let [mut start, mut length] = args[..] else { return };
    if start.name().is_some_and(|n| n.text() == "length") {
        (start, length) = (length, start);
    }
    let (Some(from), Some(count)) = (start.expr(), length.expr()) else { return };
    // `s.Length` must be the leftmost term of the length.
    let mut first = count.unparen();
    while let Some(l) = first.left().filter(|_| first.is(Kind::BinaryExpression)) {
        first = l.unparen();
    }
    let of_source = first.is(Kind::MemberAccessExpression)
        && first.name().is_some_and(|n| n.text() == "Length")
        && first.expr().map(Node::unparen).is_some_and(|e| e.text() == source || variable(ctx, e) == Some(source));
    let mut sum = Sum::default();
    let known = add_terms(ctx, from, 1, &mut sum) && {
        let mut at = count.unparen();
        let mut fine = of_source;
        while at != first && fine {
            let (Some(l), Some(r)) = (at.left(), at.right()) else { return };
            fine = matches!(at.op(), "+" | "-") && add_terms(ctx, r, if at.op() == "-" { -1 } else { 1 }, &mut sum);
            at = l.unparen();
        }
        fine
    };
    if known && sum.values().all(|v| *v == 0) {
        let edit = if length.start() > start.start() { delete(start.end()..length.end()) } else { delete(length.start()..start.start()) };
        ctx.report_fix("CA1514", node, "Without a length it runs to the end anyway", Safety::Safe, vec![edit]);
    }
}

fn immutable_pair(name: &str) -> Option<&'static str> {
    Some(match name {
        "ToImmutableArray" => "ImmutableArray",
        "ToImmutableList" => "ImmutableList",
        "ToImmutableHashSet" => "ImmutableHashSet",
        "ToImmutableDictionary" => "ImmutableDictionary",
        "ToImmutableSortedSet" => "ImmutableSortedSet",
        "ToImmutableSortedDictionary" => "ImmutableSortedDictionary",
        "ToImmutableQueue" => "ImmutableQueue",
        "ToImmutableStack" => "ImmutableStack",
        _ => return None,
    })
}

fn cancellation_guard<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(c) = node.condition().map(Node::unparen) else { return };
    let negated = c.is(Kind::PrefixUnaryExpression) && c.op() == "!";
    let Some(check) = (if negated { c.expr().map(Node::unparen) } else { Some(c) }) else { return };
    let checked = check.is(Kind::MemberAccessExpression) && check.name().is_some_and(|n| n.text() == "IsCancellationRequested");
    let Some(token) = check.expr().filter(|r| checked && ctx.model.ty(*r).is_named("System.Threading", "CancellationToken", 0)) else { return };
    let alternative = node.child(Field::Alternative);
    let body = if negated { alternative.and_then(Node::body) } else { node.child(Field::Consequence) };
    let only = body.and_then(|b| if b.is(Kind::Block) { b.first_named().filter(|_| b.named().count() == 1) } else { Some(b) });
    let Some(thrown) = only.filter(|s| s.is(Kind::ThrowStatement)).and_then(Node::expr) else { return };
    let args: Vec<Node<'a>> = thrown.args().filter_map(Node::expr).collect();
    let plain = match args[..] {
        [] => true,
        [only] => ctx.model.ty(only).is_named("System.Threading", "CancellationToken", 0),
        _ => false,
    };
    if plain && thrown.is(Kind::ObjectCreationExpression) && ctx.model.ty(thrown).is_named("System", "OperationCanceledException", 0) {
        let simple = !negated && alternative.is_none();
        // Only the same token gives the same exception.
        let safety = if args.first().is_some_and(|a| a.same_code(token)) { Safety::Safe } else { Safety::Suggestion };
        let edits = if simple { vec![replace(node, format!("{}.ThrowIfCancellationRequested();", token.text()))] } else { vec![] };
        ctx.report_fix("CA2250", node, "`ThrowIfCancellationRequested` checks and throws in one call", safety, edits);
    }
}

/// `new T { [key] = value, [key] = other }`: the later assignment overwrites the first.
fn duplicate_initializer<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !node.parent().is_some_and(|p| p.is_any(&[Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression])) {
        return;
    }
    let mut later: Vec<Vec<(Ty<'a>, &Const)>> = Vec::new();
    let mut found: Vec<Node<'a>> = Vec::new();
    let items: Vec<Node<'a>> = node.named().filter(|i| i.is(Kind::AssignmentExpression) && i.op() == "=").collect();
    for l in items.iter().rev().filter_map(|i| i.left()).filter(|l| l.is(Kind::ElementBindingExpression)) {
        // `1` and `1L` are different keys, so types count too.
        let Some(key) = l.args().map(|a| a.expr().and_then(|e| Some((ctx.model.ty(e), ctx.model.constant(e)?)))).collect::<Option<Vec<_>>>() else { continue };
        if later.contains(&key) {
            found.push(l);
        } else {
            later.push(key);
        }
    }
    for l in found.into_iter().rev() {
        let item = l.parent().filter(|p| p.is(Kind::AssignmentExpression) && p.left() == Some(l));
        let edits = item.filter(|i| i.right().is_some_and(super::edits::steady)).map(|i| vec![super::edits::without_element(i)]).unwrap_or_default();
        ctx.report_fix("CA2244", l, "A later initializer sets the same index again", Safety::Safe, edits);
    }
}

/// Types that the metrics rules never count.
fn xml_attr(tag: &str, key: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let mut from = 0;
    while let Some(i) = lower[from..].find(key) {
        let at = from + i;
        let before = at == 0 || !bytes[at - 1].is_ascii_alphanumeric();
        let after = at + key.len();
        let after_ok = after < bytes.len() && (bytes[after].is_ascii_whitespace() || bytes[after] == b'=');
        if before && after_ok {
            let mut j = after;
            while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'=' {
                j += 1;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if j < tag.len() {
                    let quote = tag.as_bytes()[j];
                    if quote == b'"' || quote == b'\'' {
                        let start = j + 1;
                        if let Some(end) = tag[start..].find(quote as char) {
                            return Some(tag[start..start + end].to_string());
                        }
                    }
                }
            }
        }
        from = at + key.len();
    }
    None
}

fn add_reference(names: &mut Vec<String>, kind: &str, include: &str, private: bool) {
    if !private || include.is_empty() {
        return;
    }
    let name = if kind == "projectreference" {
        std::path::Path::new(include).file_stem().and_then(|s| s.to_str()).unwrap_or(include).to_string()
    } else {
        let first = include.split(',').next().unwrap_or(include).trim();
        if first.to_ascii_lowercase().ends_with(".dll") || first.contains('/') || first.contains('\\') {
            std::path::Path::new(first).file_stem().and_then(|s| s.to_str()).unwrap_or(first).to_string()
        } else {
            first.to_string()
        }
    };
    if !name.is_empty() && !names.iter().any(|n| n.eq_ignore_ascii_case(&name)) {
        names.push(name);
    }
}

/// References marked `<Private>false</Private>` in the project file.
fn non_copied_references<'a>(ctx: &Ctx<'a, '_>) -> Vec<String> {
    let Some(path) = &ctx.project.info.path else { return vec![] };
    let Ok(text) = std::fs::read_to_string(path) else { return vec![] };
    let mut names = Vec::new();
    let mut rest = text.as_str();
    let mut current: Option<(String, String, bool)> = None;
    while let Some(open) = rest.find('<') {
        rest = &rest[open + 1..];
        let Some(close) = rest.find('>') else { break };
        let tag = &rest[..close];
        rest = &rest[close + 1..];
        let trimmed = tag.trim();
        if trimmed.is_empty() || trimmed.starts_with('!') || trimmed.starts_with('?') {
            continue;
        }
        let closing = trimmed.starts_with('/');
        let body = if closing { &trimmed[1..] } else { trimmed };
        let name_end = body.find(|c: char| c.is_whitespace() || c == '/').unwrap_or(body.len());
        let name = body[..name_end].to_ascii_lowercase();
        if closing {
            if let Some((kind, include, private)) = current.take() {
                if kind == name {
                    add_reference(&mut names, &kind, &include, private);
                } else {
                    current = Some((kind, include, private));
                }
            }
            continue;
        }
        let self_closing = body.trim_end().ends_with('/');
        if matches!(name.as_str(), "reference" | "projectreference") {
            let include = xml_attr(body, "include").unwrap_or_default();
            let private = xml_attr(body, "private").is_some_and(|v| v.eq_ignore_ascii_case("false"));
            if self_closing {
                add_reference(&mut names, &name, &include, private);
            } else {
                current = Some((name, include, private));
            }
        } else if name == "private" {
            if let Some((kind, include, private)) = current.take() {
                let value = rest.split('<').next().unwrap_or("").trim();
                let is_false = value.eq_ignore_ascii_case("false");
                current = Some((kind, include, private || is_false));
            }
        }
    }
    if let Some((kind, include, private)) = current {
        add_reference(&mut names, &kind, &include, private);
    }
    names
}

fn not_copied_local<'a>(ctx: &mut Ctx<'a, '_>, _: Node<'a>) {
    let names = non_copied_references(ctx);
    if names.is_empty() {
        return;
    }
    let mut found: Vec<(Node<'a>, String)> = Vec::new();
    for (n, info) in ctx.model.nodes() {
        if !n.is_any(&[Kind::Identifier, Kind::GenericName]) {
            continue;
        }
        let assembly = match info.sym {
            Sym::Type(t) if !t.assembly.is_source() => t.assembly.name.as_str(),
            Sym::Member(m) if !m.container.assembly.is_source() => m.container.assembly.name.as_str(),
            _ => continue,
        };
        if names.iter().any(|name| name.eq_ignore_ascii_case(assembly)) {
            found.push((n, assembly.to_string()));
        }
    }
    for (n, assembly) in found {
        ctx.report(
            "SymbolFromNotCopiedLocallyReferenceUsedWarning",
            n,
            format!("`{}` comes from `{assembly}`, which is not copied to the output folder", n.text()),
        );
    }
}

fn ignored_type<'a>(t: TypeRef<'a>) -> bool {
    matches!(
        t.special,
        Special::Boolean
            | Special::Byte
            | Special::Char
            | Special::Double
            | Special::Int16
            | Special::Int32
            | Special::Int64
            | Special::UInt16
            | Special::UInt32
            | Special::UInt64
            | Special::IntPtr
            | Special::UIntPtr
            | Special::SByte
            | Special::Single
            | Special::String
            | Special::Object
            | Special::ValueType
            | Special::Void
    ) || t.attribute("CompilerGeneratedAttribute").is_some()
        || t.attribute("CompilerGeneratedCodeAttribute").is_some()
        || t.name.starts_with('<')
}

fn add_ty<'a>(out: &mut FxHashSet<TypeRef<'a>>, ty: Ty<'a>) {
    match ty.kind {
        TyKind::Named(def, args) => {
            if !ignored_type(def) {
                out.insert(def);
            }
            for a in args {
                add_ty(out, *a);
            }
        }
        TyKind::Array(e, _) | TyKind::Pointer(e) => add_ty(out, e),
        TyKind::Tuple(elems, _) | TyKind::FnPointer(elems) => {
            for e in elems {
                add_ty(out, *e);
            }
        }
        _ => {}
    }
}

fn add_value<'a>(out: &mut FxHashSet<TypeRef<'a>>, v: &AttrValue<'a>) {
    match v {
        AttrValue::Type(t) => add_ty(out, *t),
        AttrValue::Array(items) => {
            for i in items {
                add_value(out, i);
            }
        }
        AttrValue::Const(_) => {}
    }
}

fn add_attr<'a>(out: &mut FxHashSet<TypeRef<'a>>, a: &Attr<'a>) {
    add_ty(out, a.ty);
    for v in a.args.iter().chain(a.named.iter().map(|(_, v)| v)) {
        add_value(out, v);
    }
}

fn scan_coupling<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, out: &mut FxHashSet<TypeRef<'a>>, root_type: bool) {
    add_ty(out, ctx.model.ty(node));
    if let Some(m) = ctx.model.member(node).filter(|m| m.is_static()) {
        add_ty(out, Ty::named(ctx.project.world, m.container, &[]));
    }
    if let Some(c) = ctx.model.call(node).filter(|c| c.is_static() || c.is_extension()) {
        add_ty(out, Ty::named(ctx.project.world, c.container, &[]));
    }
    for child in node.named() {
        let nested = child.kind().is_type_declaration()
            || child.is(Kind::LocalFunctionStatement)
            || child.kind().is_member_declaration() && !child.is(Kind::AccessorDeclaration);
        if nested || root_type && child.is(Kind::AccessorDeclaration) {
            continue;
        }
        scan_coupling(ctx, child, out, root_type);
    }
}

fn member_coupling<'a>(ctx: &Ctx<'a, '_>, decl: Node<'a>, m: MemberRef<'a>, out: &mut FxHashSet<TypeRef<'a>>) {
    add_ty(out, m.ty);
    for p in m.params {
        add_ty(out, p.ty);
    }
    for a in m.attributes() {
        add_attr(out, a);
    }
    for a in m.return_attributes() {
        add_attr(out, a);
    }
    scan_coupling(ctx, decl, out, false);
}

fn type_coupling<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, t: TypeRef<'a>) -> FxHashSet<TypeRef<'a>> {
    let mut out = FxHashSet::default();
    for a in t.attributes() {
        add_attr(&mut out, a);
    }
    if let Some(b) = t.base() {
        add_ty(&mut out, b);
    }
    for i in t.interfaces() {
        add_ty(&mut out, *i);
    }
    scan_coupling(ctx, node, &mut out, true);
    for m in t.members().all.iter().filter(|m| !m.flags.has(Flags::SYNTHESIZED)) {
        if let Some(d) = m.decl.filter(|d| std::ptr::eq(d.file(), ctx.file)) {
            member_coupling(ctx, d, m, &mut out);
        }
    }
    let mut c = Some(t);
    while let Some(x) = c {
        out.remove(x);
        c = x.container;
    }
    out
}

fn member_coupling_full<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, m: MemberRef<'a>) -> FxHashSet<TypeRef<'a>> {
    let mut out = FxHashSet::default();
    member_coupling(ctx, node, m, &mut out);
    let mut c = Some(m.container);
    while let Some(x) = c {
        out.remove(x);
        c = x.container;
    }
    out
}

fn coupling<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !ctx.enabled("CA1506") {
        return;
    }
    if node.is(Kind::VariableDeclarator) && ctx.model.member_at(node).is_none() {
        return;
    }
    let (at, label, threshold, types) = if node.kind().is_type_declaration() {
        let Some(t) = ctx.model.type_at(node) else { return };
        let Some(at) = node.name() else { return };
        (at, t.name.to_string(), 95, type_coupling(ctx, node, t))
    } else {
        let Some(m) = ctx.model.member_at(node) else { return };
        if m.flags.has(Flags::SYNTHESIZED) {
            return;
        }
        let at = node.name().or_else(|| node.find(Kind::This)).or_else(|| node.operator()).unwrap_or(node);
        (at, m.name.to_string(), 40, member_coupling_full(ctx, node, m))
    };
    if types.len() > threshold {
        let namespaces: FxHashSet<&str> = types.iter().map(|t| t.namespace).collect();
        ctx.report(
            "CA1506",
            at,
            format!(
                "`{label}` is coupled with {} different types from {} different namespaces; keep it below {}",
                types.len(),
                namespaces.len(),
                threshold + 1
            ),
        );
    }
}

#[derive(Default)]
struct Metrics<'a> {
    lines: u64,
    ops: u64,
    operands: u64,
    distinct_ops: FxHashSet<(&'static str, &'a str)>,
    distinct_operands: FxHashSet<Sym<'a>>,
    literal_operands: FxHashSet<&'a str>,
    complexity: u64,
    any: bool,
}

impl<'a> Metrics<'a> {
    fn union(&mut self, other: &Metrics<'a>) {
        self.lines += other.lines;
        self.ops += other.ops;
        self.operands += other.operands;
        self.distinct_ops.extend(other.distinct_ops.iter().copied());
        self.distinct_operands.extend(other.distinct_operands.iter().copied());
        self.literal_operands.extend(other.literal_operands.iter().copied());
        self.complexity += other.complexity;
        self.any |= other.any;
    }
    fn volume(&self) -> f64 {
        let vocab = (self.distinct_ops.len() + self.distinct_operands.len() + self.literal_operands.len()) as f64;
        if vocab <= 1.0 { 0.0 } else { (self.ops + self.operands) as f64 * vocab.log2() }
    }
    fn mi(&self) -> i32 {
        let volume = self.volume().max(0.0).ln().max(0.0);
        let lines = if self.lines == 0 { 0.0 } else { (self.lines as f64).ln().max(0.0) };
        let raw = 171.0 - 5.2 * volume - 0.23 * self.complexity as f64 - 16.2 * lines;
        (raw.max(0.0) / 171.0 * 100.0).round() as i32
    }
}

fn operand<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, m: &mut Metrics<'a>) {
    let sym = ctx.model.sym(node);
    if sym != Sym::None {
        m.distinct_operands.insert(sym);
    } else {
        m.literal_operands.insert(node.text());
    }
    m.operands += 1;
}

fn count_metrics<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, m: &mut Metrics<'a>, root: Node<'a>) {
    if node != root && (node.kind().is_type_declaration() || node.kind().is_member_declaration() || node.is(Kind::LocalFunctionStatement)) {
        return;
    }
    let kind = node.kind();
    match kind {
        Kind::ExpressionStatement
        | Kind::LocalDeclarationStatement
        | Kind::IfStatement
        | Kind::SwitchStatement
        | Kind::ForStatement
        | Kind::ForeachStatement
        | Kind::WhileStatement
        | Kind::DoStatement
        | Kind::TryStatement
        | Kind::LockStatement
        | Kind::UsingStatement
        | Kind::FixedStatement
        | Kind::CheckedStatement
        | Kind::UnsafeStatement
        | Kind::ThrowStatement
        | Kind::YieldStatement
        | Kind::GotoStatement
        | Kind::BreakStatement
        | Kind::ContinueStatement => m.lines += 1,
        Kind::ReturnStatement if node.expr().is_some() => m.lines += 1,
        _ => {}
    }
    if matches!(kind, Kind::VariableDeclarator) && node.child(Field::Value).is_some() {
        m.lines += 1;
    }
    let operator: Option<(&'static str, &'a str)> = match kind {
        Kind::BinaryExpression | Kind::PrefixUnaryExpression | Kind::PostfixUnaryExpression | Kind::AssignmentExpression => Some(("op", node.op())),
        Kind::InvocationExpression => Some(("invoke", "")),
        Kind::ObjectCreationExpression | Kind::ImplicitObjectCreationExpression => Some(("new", "")),
        Kind::ElementAccessExpression => Some(("index", "")),
        Kind::CastExpression => Some(("cast", "")),
        Kind::AsExpression => Some(("as", "")),
        Kind::IsExpression | Kind::IsPatternExpression => Some(("is", "")),
        Kind::ConditionalExpression => Some(("cond", "")),
        Kind::ConditionalAccessExpression => Some(("cond?", "")),
        Kind::AwaitExpression => Some(("await", "")),
        Kind::LambdaExpression | Kind::AnonymousMethodExpression => Some(("lambda", "")),
        Kind::TypeofExpression | Kind::SizeofExpression | Kind::DefaultExpression => Some(("typeop", "")),
        Kind::SwitchExpression => Some(("switch", "")),
        Kind::ThrowExpression => Some(("throw", "")),
        Kind::RangeExpression => Some(("range", "")),
        Kind::ArrayCreationExpression | Kind::ImplicitArrayCreationExpression | Kind::InitializerExpression | Kind::CollectionExpression => Some(("init", "")),
        Kind::AnonymousObjectCreationExpression => Some(("anon", "")),
        Kind::InterpolatedStringExpression => Some(("interp", "")),
        Kind::WithExpression => Some(("with", "")),
        Kind::ReturnStatement if node.expr().is_some() => Some(("return", "")),
        _ => None,
    };
    if let Some(op) = operator {
        m.ops += 1;
        m.distinct_ops.insert(op);
    }
    match kind {
        Kind::Identifier
        | Kind::GenericName
        | Kind::PredefinedType
        | Kind::IntegerLiteral
        | Kind::RealLiteral
        | Kind::StringLiteral
        | Kind::VerbatimStringLiteral
        | Kind::RawStringLiteral
        | Kind::CharacterLiteral
        | Kind::BooleanLiteral
        | Kind::NullLiteral
        | Kind::This
        | Kind::Base => operand(ctx, node, m),
        _ => {}
    }
    let branch = match kind {
        Kind::IfStatement | Kind::ConditionalExpression | Kind::ConditionalAccessExpression => true,
        k if k.is_loop() => true,
        Kind::CaseLabel | Kind::DefaultLabel => true,
        Kind::BinaryExpression => matches!(node.op(), "&&" | "||" | "??") || matches!(node.op(), "&" | "|") && ctx.model.ty(node).is_bool(),
        _ => false,
    };
    if branch {
        m.complexity += 1;
    }
    for child in node.named() {
        count_metrics(ctx, child, m, root);
    }
}

fn member_metrics<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, m: MemberRef<'a>) -> Metrics<'a> {
    let mut out = Metrics::default();
    if m.is_field() || m.kind == MemberKind::Event && node.is(Kind::VariableDeclarator) {
        if let Some(v) = node.child(Field::Value) {
            out.any = true;
            count_metrics(ctx, v, &mut out, v);
        }
    } else if m.is_property() || m.kind == MemberKind::Indexer {
        if let Some(arrow) = node.find(Kind::ArrowExpressionClause) {
            out.any = true;
            count_metrics(ctx, arrow, &mut out, arrow);
        }
        for a in node.find_all(Kind::AccessorDeclaration) {
            out.any = true;
            count_metrics(ctx, a, &mut out, a);
        }
    } else if m.kind == MemberKind::Event {
        for a in node.find_all(Kind::AccessorDeclaration) {
            out.any = true;
            count_metrics(ctx, a, &mut out, a);
        }
    } else if let Some(body) = node.body().or_else(|| node.find(Kind::ArrowExpressionClause)) {
        out.any = true;
        count_metrics(ctx, body, &mut out, body);
    }
    if out.any {
        out.complexity += 1;
    }
    out
}

fn maintainability<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !ctx.enabled("CA1505") {
        return;
    }
    if node.is(Kind::VariableDeclarator) && ctx.model.member_at(node).is_none() {
        return;
    }
    if node.kind().is_type_declaration() {
        let Some(t) = ctx.model.type_at(node) else { return };
        let Some(at) = node.name() else { return };
        let mut total = Metrics::default();
        let mut effective = 0u64;
        let mut single_mi = None;
        let mut field_threshold = 99i32;
        let mut fields: Vec<(MemberRef<'a>, i32)> = Vec::new();
        for m in t.members().all.iter().copied().filter(|m| m.container == t && !m.flags.has(Flags::SYNTHESIZED)) {
            let Some(d) = m.decl.filter(|d| std::ptr::eq(d.file(), ctx.file)) else { continue };
            let metrics = member_metrics(ctx, d, m);
            let mi = metrics.mi();
            if m.is_field() {
                if metrics.any && mi <= field_threshold {
                    field_threshold -= 4;
                    fields.push((m, mi));
                } else {
                    total.union(&metrics);
                }
                continue;
            }
            effective += 1;
            single_mi = if effective == 1 { Some(mi) } else { None };
            total.union(&metrics);
        }
        for (m, mi) in fields {
            if let Some(d) = m.decl {
                effective += 1;
                single_mi = if effective == 1 { Some(mi) } else { None };
                total.union(&member_metrics(ctx, d, m));
            }
        }
        let mi = if effective == 0 {
            100
        } else if effective == 1 && single_mi.is_some() {
            single_mi.unwrap_or_default()
        } else {
            let n = effective as f64;
            let volume = (total.volume() / n).max(1.0).ln().max(0.0);
            let lines = if total.lines == 0 { 0.0 } else { (total.lines as f64 / n).ln().max(0.0) };
            let raw = 171.0 - 5.2 * volume - 0.23 * (total.complexity as f64 / n) - 16.2 * lines;
            (raw.max(0.0) / 171.0 * 100.0).round() as i32
        };
        if mi < 10 {
            ctx.report("CA1505", at, format!("`{}` has a maintainability index of {mi}; keep it at least 10", t.name));
        }
        return;
    }
    let Some(m) = ctx.model.member_at(node) else { return };
    if m.flags.has(Flags::SYNTHESIZED) {
        return;
    }
    let at = node.name().or_else(|| node.find(Kind::This)).or_else(|| node.operator()).unwrap_or(node);
    let metrics = member_metrics(ctx, node, m);
    let mi = metrics.mi();
    if metrics.any && mi < 10 {
        ctx.report("CA1505", at, format!("`{}` has a maintainability index of {mi}; keep it at least 10", m.name));
    }
}

fn metrics_config<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !ctx.project.files.first().is_some_and(|f| std::ptr::eq(*f, ctx.file)) {
        return;
    }
    let path = ctx.project.info.dir.join("CodeMetricsConfig.txt");
    let Ok(text) = std::fs::read_to_string(path) else { return };
    let valid_kind = |k: &str| matches!(k, "Assembly" | "Namespace" | "Type" | "Method" | "Field" | "Event" | "Property");
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let Some((left, right)) = line.split_once(':') else {
            ctx.report("CA1509", node.first_leaf().range(), "Invalid entry in `CodeMetricsConfig.txt`");
            return;
        };
        let threshold = right.trim();
        let left = left.trim();
        let valid = !threshold.is_empty()
            && threshold.chars().all(|c| c.is_ascii_digit())
            && match left.split_once('(') {
                Some((rule, rest)) => rest.strip_suffix(')').is_some_and(valid_kind) && matches!(rule.trim(), "CA1501" | "CA1502" | "CA1505" | "CA1506"),
                None => matches!(left, "CA1501" | "CA1502" | "CA1505" | "CA1506"),
            };
        if !valid {
            ctx.report("CA1509", node.first_leaf().range(), "Invalid entry in `CodeMetricsConfig.txt`");
            return;
        }
    }
}
