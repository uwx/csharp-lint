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
    Check { ids: &["SymbolFromNotCopiedLocallyReferenceUsedWarning"], kinds: &[Kind::CompilationUnit], run: not_copied_local },
    Check { ids: &["CA1505"], kinds: METRIC_DECLS, run: maintainability },
    Check { ids: &["CA1506"], kinds: METRIC_DECLS, run: coupling },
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

/// Names that differ from an earlier one only by case, one per group.
fn case_clashes(names: impl Iterator<Item = &'static str>) -> usize {
    let mut groups: FxHashMap<String, Vec<&'static str>> = FxHashMap::default();
    for name in names {
        let group = groups.entry(name.to_lowercase()).or_default();
        if !group.contains(&name) {
            group.push(name);
        }
    }
    groups.values().filter(|g| g.len() > 1).count()
}

fn types(ctx: &mut Ctx, node: Node) {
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

fn parameter_names(ctx: &mut Ctx, node: Node) {
    let Some(owner) = node.parent().filter(|p| p.is_any(&[Kind::MethodDeclaration, Kind::ConstructorDeclaration, Kind::IndexerDeclaration])) else { return };
    if !ctx.model.enclosing_type(node).is_some_and(|t| t.is_externally_visible()) {
        return;
    }
    if case_clashes(node.find_all(Kind::Parameter).filter_map(Node::name).map(Node::text)) > 0 {
        let at = owner.name().or_else(|| owner.children().find(|c| c.text() == "this")).unwrap_or(node);
        ctx.report("CA1708", at, "Parameters have names that differ only by case");
    }
}

fn property_setter(ctx: &mut Ctx, node: Node) {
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

fn memory_manager_finalizer(ctx: &mut Ctx, node: Node) {
    let Some(t) = ctx.model.enclosing_type(node) else { return };
    let manager = ctx.project.base_chain(t.self_ty()).skip(1).filter_map(Ty::def).any(|b| b.is_named("System.Buffers", "MemoryManager") && b.arity == 1);
    if manager {
        if let Some(name) = node.name() {
            ctx.report("CA2015", name, format!("A finalizer on `{}` may free memory still in use", t.name));
        }
    }
}

/// `_ = value` gives the value no type to convert to.
pub fn is_discard_assignment(ctx: &Ctx, assignment: Node) -> bool {
    assignment.is(Kind::AssignmentExpression) && assignment.left().is_some_and(|l| l.text() == "_" && ctx.model.sym(l) == Sym::None)
}

/// The value of an expression goes nowhere, so that it has to stay a call or a creation.
pub fn is_discarded(ctx: &Ctx, node: Node) -> bool {
    let Some(parent) = node.parent() else { return false };
    match parent.kind() {
        Kind::ExpressionStatement => true,
        Kind::ForStatement => parent.condition() != Some(node),
        Kind::ArrowExpressionClause => parent.parent().and_then(Node::ty).is_some_and(|t| ctx.model.ty(t).is_void()),
        Kind::LambdaExpression => ctx.model.converted(parent).def().and_then(|d| d.invoke()).is_some_and(|m| m.ty.is_void()),
        _ => false,
    }
}

fn unused_instance(ctx: &mut Ctx, node: Node) {
    if is_discarded(ctx, node) {
        ctx.report("CA1806", node, "This creates an object that nothing uses");
    }
}

fn calls(ctx: &mut Ctx, node: Node) {
    let Some(m) = ctx.model.call(node) else { return };
    let args: Vec<Node> = node.args().filter_map(Node::expr).collect();
    if let Some(name) = immutable_pair(m.name).filter(|_| m.container.namespace == "System.Collections.Immutable") {
        let arity = usize::from(name.ends_with("Dictionary")) + 1;
        let same = |n: Node| ctx.model.ty(n).def().is_some_and(|d| d.namespace == "System.Collections.Immutable" && d.name == name && d.arity == arity);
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
type Sum = FxHashMap<&'static str, i64>;

fn add_terms(ctx: &Ctx, node: Node, sign: i64, sum: &mut Sum) -> bool {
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
fn variable(ctx: &Ctx, node: Node) -> Option<&'static str> {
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
fn redundant_length(ctx: &mut Ctx, node: Node) {
    let Some(receiver) = node.expr().filter(|c| c.is(Kind::MemberAccessExpression)).and_then(Node::expr).map(Node::unparen) else { return };
    let literal = receiver.is(Kind::StringLiteral).then(|| receiver.text());
    let Some(source) = literal.or_else(|| variable(ctx, receiver)) else { return };
    let args: Vec<Node> = node.args().collect();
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

fn cancellation_guard(ctx: &mut Ctx, node: Node) {
    let Some(c) = node.condition().map(Node::unparen) else { return };
    let negated = c.is(Kind::PrefixUnaryExpression) && c.op() == "!";
    let Some(check) = (if negated { c.expr().map(Node::unparen) } else { Some(c) }) else { return };
    let checked = check.is(Kind::MemberAccessExpression) && check.name().is_some_and(|n| n.text() == "IsCancellationRequested");
    let Some(token) = check.expr().filter(|r| checked && ctx.model.ty(*r).is_named("System.Threading", "CancellationToken", 0)) else { return };
    let alternative = node.child(Field::Alternative);
    let body = if negated { alternative.and_then(Node::body) } else { node.child(Field::Consequence) };
    let only = body.and_then(|b| if b.is(Kind::Block) { b.first_named().filter(|_| b.named().count() == 1) } else { Some(b) });
    let Some(thrown) = only.filter(|s| s.is(Kind::ThrowStatement)).and_then(Node::expr) else { return };
    let args: Vec<Node> = thrown.args().filter_map(Node::expr).collect();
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
fn duplicate_initializer(ctx: &mut Ctx, node: Node) {
    if !node.parent().is_some_and(|p| p.is_any(&[Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression])) {
        return;
    }
    let mut later: Vec<Vec<(Ty, &Const)>> = Vec::new();
    let mut found: Vec<Node> = Vec::new();
    let items: Vec<Node> = node.named().filter(|i| i.is(Kind::AssignmentExpression) && i.op() == "=").collect();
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
fn non_copied_references(ctx: &Ctx) -> Vec<String> {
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

fn not_copied_local(ctx: &mut Ctx, _: Node) {
    let names = non_copied_references(ctx);
    if names.is_empty() {
        return;
    }
    let mut found: Vec<(Node, String)> = Vec::new();
    for (n, info) in ctx.model.nodes() {
        if !n.is_any(&[Kind::Identifier, Kind::GenericName]) {
            continue;
        }
        let assembly = match info.sym {
            Sym::Type(t) => t.assembly.name.as_str(),
            Sym::Member(m) => m.container.assembly.name.as_str(),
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
