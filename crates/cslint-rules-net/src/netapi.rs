//! The SDK's `CA` rules about how library APIs are called.
use cslint_lint::Edit;
use cslint_lint::semantic::bind::Sym;
use cslint_lint::semantic::symbol::{Const, Flags, MemberKind, MemberRef, Special};
use cslint_lint::semantic::ty::Ty;
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx, Safety, insert, replace};
use cslint_rules_base::edits::{receiver, type_name, without_field};

pub const CHECKS: &[Check] = &[
    Check {
        ids: &[
            "CA1303", "CA1304", "CA1305", "CA1309", "CA1311", "CA1835", "CA1846", "CA1850", "CA1861", "CA1865", "CA1866", "CA1867", "CA1870", "CA1872",
            "CA2008", "CA2018", "CA2022", "CA2234", "CA2241", "CA2248",
        ],
        kinds: &[Kind::InvocationExpression],
        run: calls,
    },
    Check { ids: &["CA1837", "CA1839", "CA1840", "CA1849", "CA2024"], kinds: &[Kind::MemberAccessExpression], run: properties },
    Check { ids: &["CA1820", "CA1845", "CA1862", "CA2249"], kinds: &[Kind::BinaryExpression], run: comparisons },
    Check { ids: &["CA1512", "CA1513", "CA1853", "CA1868"], kinds: &[Kind::IfStatement], run: guards },
    Check { ids: &["CA2002"], kinds: &[Kind::LockStatement], run: weak_lock },
    Check { ids: &["CA2014"], kinds: &[Kind::StackallocExpression], run: stack_in_loop },
    Check { ids: &["CA2020"], kinds: &[Kind::CastExpression], run: native_int_cast },
    Check { ids: &["CA2208"], kinds: &[Kind::ObjectCreationExpression], run: argument_exception },
    Check { ids: &["CA2019", "CA2259", "CA1823"], kinds: &[Kind::VariableDeclarator], run: fields },
    Check { ids: &["CA1417", "CA1838", "CA2101", "CA5392", "CA2255"], kinds: &[Kind::MethodDeclaration], run: native },
    Check { ids: &["CA1066", "CA1067", "CA1812"], kinds: &[Kind::ClassDeclaration, Kind::StructDeclaration, Kind::RecordDeclaration], run: types },
    Check { ids: &["CA5399", "CA5400"], kinds: &[Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression], run: insecure_http_client },
    Check { ids: &["CA2215"], kinds: &[Kind::MethodDeclaration], run: base_dispose },
    Check { ids: &["CA1869"], kinds: &[Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression], run: serializer_options },
];

fn arguments<'a>(node: Node<'a>) -> Vec<Node<'a>> {
    node.args().filter_map(Node::expr).collect()
}

/// The invoked name, `ToLower` in `s.ToLower()`.
fn invoked<'a>(call: Node<'a>) -> Node<'a> {
    call.expr().and_then(|e| e.name().or(Some(e))).unwrap_or(call)
}

fn string<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> Option<&'a str> {
    ctx.model.constant(node).and_then(Const::as_str)
}

fn is_static_member<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, namespace: &str, ty: &str, name: &str) -> bool {
    ctx.model.member(node).is_some_and(|m| m.is(namespace, ty, name))
}

/// Another overload of `m` that takes `extra` before or after the same parameters.
fn overload_with<'a>(ctx: &Ctx<'a, '_>, m: MemberRef<'a>, extra: impl Fn(Ty<'a>) -> bool) -> bool {
    ctx.project.lookup(m.container.self_ty(), m.name).iter().any(|f| {
        let o = f.member;
        let fits = |rest: &[cslint_lint::semantic::symbol::Param<'a>]| rest.iter().zip(m.params).all(|(a, b)| a.ty.same(b.ty));
        o.params.len() == m.params.len() + 1
            && o.is_static() == m.is_static()
            && (extra(o.params[m.params.len()].ty) && fits(&o.params[..m.params.len()]) || extra(o.params[0].ty) && fits(&o.params[1..]))
    })
}

/// `await call` or `await call.ConfigureAwait(false)`: nothing else sees whether this is a `Task` or a `ValueTask`.
fn awaited<'a>(call: Node<'a>) -> bool {
    let whole = call.outer_paren();
    let Some(p) = whole.parent() else { return false };
    let configured = p.is(Kind::MemberAccessExpression) && p.name().is_some_and(|n| n.text() == "ConfigureAwait");
    p.is(Kind::AwaitExpression) || configured && p.parent().is_some_and(|c| c.outer_paren().parent_kind() == Kind::AwaitExpression)
}

/// `stream.ReadAsync(buffer, offset, count, token)` as `stream.ReadAsync(buffer.AsMemory(offset, count), token)`.
fn memory_overload<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, args: &[Node<'a>]) -> Vec<cslint_lint::Edit> {
    let [buffer, offset, count, rest @ ..] = args else { return vec![] };
    let Some(list) = node.find(Kind::ArgumentList) else { return vec![] };
    let open = list.first_leaf();
    let close = list.last_leaf();
    if open.text() != "(" || close.text() != ")" || !ctx.project.has_type("System.MemoryExtensions") {
        return vec![];
    }
    let mut text = format!("global::System.MemoryExtensions.AsMemory({}, {}, {})", buffer.text(), offset.text(), count.text());
    for extra in rest {
        text.push_str(&format!(", {}", extra.text()));
    }
    vec![cslint_lint::Edit { range: open.end()..close.start(), text }]
}

/// `SHA256.Create().ComputeHash(data)` as `SHA256.HashData(data)`.
fn hash_data<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, receiver: Node<'a>, m: MemberRef<'a>, args: &[Node<'a>]) -> Vec<cslint_lint::Edit> {
    let Some(def) = ctx.model.ty(receiver).def() else { return vec![] };
    let Some(name) = node.expr().filter(|e| e.is(Kind::MemberAccessExpression)).and_then(|e| e.name()) else { return vec![] };
    if !ctx.project.has_type(&format!("{}.{}", def.namespace, def.name)) || args.len() > 1 || m.name != "ComputeHash" {
        return vec![];
    }
    let type_name = cslint_rules_base::edits::type_name(ctx, node, def.namespace, def.name);
    let mut edits = vec![cslint_lint::replace(name, "HashData")];
    if receiver.is(Kind::InvocationExpression) {
        edits.push(cslint_lint::replace(receiver, type_name));
    } else {
        let local = ctx.model.local(receiver);
        if local.is_none_or(|l| ctx.model.nodes().filter(|(n, i)| n.is(Kind::Identifier) && i.sym == Sym::Local(l)).count() > 2) {
            return vec![];
        }
        edits.push(cslint_lint::replace(receiver, type_name));
    }
    edits
}

fn calls<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    let args = arguments(node);
    let name = invoked(node);
    uri_arguments(ctx, node, m, name, &args);
    let receiver = node.expr().filter(|e| e.is(Kind::MemberAccessExpression)).and_then(Node::expr);
    let culture = |t: Ty<'a>| t.is_named("System.Globalization", "CultureInfo", 0);
    if overload_with(ctx, m, culture) && !args.iter().any(|a| culture(ctx.model.ty(*a))) && !matches!(m.name, "Format" | "Parse") {
        ctx.report("CA1304", node, format!("The result of `{}` depends on the current culture", m.name));
    }
    let text = matches!(m.container.special, Special::String | Special::Char);
    if text
        && matches!(m.name, "ToLower" | "ToUpper")
        && args.iter().all(|a| !culture(ctx.model.ty(*a)))
        && m.params.iter().all(|p| p.ty.is(Special::String) || p.ty.is(Special::Char))
    {
        if !m.is_static() {
            ctx.report_fix(
                "CA1311",
                name,
                format!("Say which culture `{}` uses, or call the invariant version", m.name),
                Safety::Suggestion,
                if args.is_empty() { vec![insert(name.end(), "Invariant")] } else { vec![] },
            );
        }
    }
    if m.container.special == Special::String && matches!(m.name, "Compare" | "Equals") {
        for a in &args {
            let invariant = ctx.model.member(*a).is_some_and(|v| v.container.name == "StringComparison" && v.name.starts_with("InvariantCulture"))
                || is_static_member(ctx, *a, "System.Globalization", "CultureInfo", "InvariantCulture") && m.name == "Compare";
            if invariant {
                let name = a.name().filter(|n| {
                    n.text().starts_with("InvariantCulture")
                        && a.is(Kind::MemberAccessExpression)
                        && ctx.model.member(*a).is_some_and(|v| v.container.name == "StringComparison")
                });
                let edits = name.map(|n| replace(n, n.text().replace("InvariantCulture", "Ordinal"))).into_iter().collect();
                ctx.report_fix("CA1309", *a, "Compare text by ordinal value", Safety::Suggestion, edits);
            }
        }
    }
    // `builder.Append($"{x}")` formats with the current culture.
    let handled = m.container.is_named("System.Text", "StringBuilder") && matches!(m.name, "Append" | "AppendLine") && m.params.len() == 1;
    if handled && args.first().is_some_and(|a| a.is(Kind::InterpolatedStringExpression) && a.find(Kind::Interpolation).is_some()) {
        ctx.report("CA1305", node, format!("`{}` formats with the current culture; pass an `IFormatProvider`", m.name));
    }
    single_character(ctx, node, m, &args, name);
    console_text(ctx, m, &args);
    format_arguments(ctx, node, m, &args);
    constant_arrays(ctx, node, m, &args);
    if let Some(r) = receiver {
        let stream = ctx.project.base_chain(ctx.model.ty(r)).any(|t| t.is_named("System.IO", "Stream", 0));
        let bytes = m.params.len() >= 3 && m.params[0].ty.element().is_some_and(|e| e.is(Special::Byte));
        if stream && matches!(m.name, "ReadAsync" | "WriteAsync") && bytes && awaited(node) {
            let edits = memory_overload(ctx, node, &args);
            ctx.report_fix("CA1835", node, "The `Memory<byte>` overload avoids an allocation", Safety::Safe, edits);
        }
        // A short read goes unnoticed when the count is thrown away.
        let statement =
            node.parent().map(|p| if p.is(Kind::AwaitExpression) { p.parent().unwrap_or(p) } else { p }).filter(|p| p.is(Kind::ExpressionStatement));
        if stream && statement.is_some() && matches!(m.name, "Read" | "ReadAsync") {
            let replacement = if m.name == "Read" { "ReadExactly" } else { "ReadExactlyAsync" };
            let exists = ctx.project.find_type("System.IO", "Stream", 0).is_some_and(|t| !t.members().named(replacement).is_empty());
            let edits = statement
                .filter(|s| std::ptr::eq(s.file(), ctx.file) && exists)
                .and_then(|stmt| {
                    let method = node.expr().filter(|c| c.is(Kind::MemberAccessExpression)).and_then(|c| c.name())?;
                    let offset = (method.start() - stmt.start()) as usize;
                    let mut text = stmt.text().to_string();
                    text.replace_range(offset..offset + method.text().len(), replacement);
                    Some(vec![replace(stmt, text)])
                })
                .unwrap_or_default();
            ctx.report_fix("CA2022", node, format!("`{}` may read fewer bytes than asked for", m.name), Safety::Suggestion, edits);
        }
        let algorithm = ctx
            .model
            .ty(r)
            .def()
            .is_some_and(|d| d.namespace == "System.Security.Cryptography" && matches!(d.name, "MD5" | "SHA1" | "SHA256" | "SHA384" | "SHA512"));
        let fresh = ctx.model.local(r).and_then(|l| l.decl.child(Field::Value)).and_then(|v| ctx.model.call(v)).is_some_and(|c| c.name == "Create");
        if algorithm && fresh && m.name == "ComputeHash" {
            let edits = hash_data(ctx, node, r, m, &args);
            ctx.report_fix("CA1850", node, "The static `HashData` method needs no instance", Safety::Suggestion, edits);
        }
        // `BitConverter.ToString(x).Replace("-", "")`
        if m.name == "Replace" && args.len() == 2 && string(ctx, args[0]) == Some("-") && string(ctx, args[1]) == Some("") {
            if ctx.model.call(r).is_some_and(|c| c.is("System", "BitConverter", "ToString")) && ctx.project.has_type("System.Convert") {
                let source: Vec<Node<'a>> = r.args().filter_map(Node::expr).collect();
                let edits = if let [arg] = source[..] {
                    vec![replace(node, format!("{}.ToHexString({})", type_name(ctx, node, "System", "Convert"), arg.text()))]
                } else {
                    vec![]
                };
                ctx.report_fix("CA1872", node, "`Convert.ToHexString` does this", Safety::Safe, edits);
            }
        }
    }
    let scheduler = m.params.iter().any(|p| p.ty.is_named("System.Threading.Tasks", "TaskScheduler", 0));
    let factory = m.is("System.Threading.Tasks", "TaskFactory", "StartNew");
    let continuation = m.name == "ContinueWith" && m.container.namespace == "System.Threading.Tasks";
    if (factory || continuation) && !scheduler {
        ctx.report("CA2008", node, format!("Name the scheduler `{}` runs on", m.name));
    }
    if m.is("System", "Buffer", "BlockCopy") {
        if let [source, _, _, _, count] = args[..] {
            let bytes = |t: Ty<'a>| t.element().is_some_and(|e| matches!(e.special(), Special::Byte | Special::SByte | Special::Boolean));
            let length = count.is(Kind::MemberAccessExpression) && count.name().is_some_and(|n| n.text() == "Length");
            if length && count.expr().is_some_and(|e| !bytes(ctx.model.ty(e))) && !bytes(ctx.model.ty(source)) {
                ctx.report("CA2018", count, "`BlockCopy` counts bytes, not elements");
            }
        }
    }
    if m.name == "HasFlag" && m.container.special == Special::Enum {
        if let (Some(r), [a]) = (receiver, &args[..]) {
            let (own, other) = (ctx.model.ty(r), ctx.model.ty(*a));
            if own.is_enum() && other.is_enum() && !own.same(other) {
                ctx.report("CA2248", node, "The flag belongs to another enum");
            }
        }
    }
}

/// `StartsWith("a")`, which has a `char` overload.
/// `'a'` for `"a"`.
fn char_literal<'a>(text: Node<'a>) -> Option<String> {
    let inner = text.text().strip_prefix('"')?.strip_suffix('"').filter(|t| text.is(Kind::StringLiteral) && !t.starts_with('"'))?;
    Some(match inner {
        "'" => "'\\''".to_string(),
        "\\\"" => "'\"'".to_string(),
        _ => format!("'{inner}'"),
    })
}

fn single_character<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>, m: MemberRef<'a>, args: &[Node<'a>], name: Node<'a>) {
    if m.container.special == Special::String && matches!(m.name, "StartsWith" | "EndsWith" | "IndexOf" | "LastIndexOf") {
        if !args.first().is_some_and(|a| string(ctx, *a).is_some_and(|s| s.chars().count() == 1)) {
            return;
        }
        let comparison = args.get(1).and_then(|a| ctx.model.member(*a)).map(|c| c.name);
        // `StartsWith("a")` follows the culture, `StartsWith('a')` does not.
        let one = |p: &cslint_lint::semantic::symbol::Param<'a>| p.ty.is(Special::Char);
        let overload = cslint_rules_base::edits::one_target(ctx)
            && ctx.project.lookup(m.container.self_ty(), m.name).iter().any(|f| matches!(f.member.params, [p] if one(p)));
        let end = args.last().map_or(node.end(), |a| a.end());
        let character = args.first().and_then(|a| char_literal(*a)).filter(|_| overload && args.len() <= 2);
        let edits: Vec<Edit> = character.zip(args.first()).map(|(c, a)| Edit { range: a.start()..end, text: c }).into_iter().collect();
        let at = name.end()..node.end();
        match comparison {
            Some("Ordinal") => ctx.report_fix("CA1865", at, "Pass a `char`", Safety::Safe, edits),
            Some("InvariantCulture") => ctx.report_fix("CA1865", at, "Pass a `char`", Safety::Suggestion, edits),
            Some("CurrentCulture") if args.len() == 2 => {
                ctx.report_fix("CA1867", at, "Pass a `char` if the culture does not matter", Safety::Suggestion, edits)
            }
            None if args.len() == 1 => ctx.report_fix("CA1866", at, "Pass a `char`", Safety::Suggestion, edits),
            _ => {}
        }
    }
    let span = |t: Ty<'a>| t.is_named("System", "ReadOnlySpan", 1) && t.args().first().is_some_and(|e| e.is(Special::Char));
    // `sb.Append(s.Substring(1))` where a span would do.
    for (i, a) in args.iter().enumerate() {
        let slices = ctx.model.call(*a).is_some_and(|c| c.container.special == Special::String && c.name == "Substring");
        if slices && m.name != "Concat" && m.params.get(i).is_some_and(|p| p.ty.is(Special::String)) {
            let accepts =
                ctx.project.lookup(m.container.self_ty(), m.name).iter().any(|f| f.member.params.len() >= m.params.len() && span(f.member.params[i].ty));
            if accepts {
                let imported = type_name(ctx, node, "System", "MemoryExtensions") == "MemoryExtensions";
                let edits = a
                    .expr()
                    .and_then(Node::name)
                    .filter(|_| imported && cslint_rules_base::edits::one_target(ctx))
                    .map(|n| replace(n, "AsSpan"))
                    .into_iter()
                    .collect();
                ctx.report_fix("CA1846", *a, "A span slice copies nothing", Safety::Suggestion, edits);
            }
        }
    }
}

fn uri_arguments<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>, m: MemberRef<'a>, name: Node<'a>, args: &[Node<'a>]) {
    // A string argument where the same method has a `Uri` overload at that position.
    for (i, a) in args.iter().enumerate() {
        if !m.params.get(i).is_some_and(|p| p.ty.is_string()) || !ctx.model.ty(*a).is_string() {
            continue;
        }
        let alternate = ctx.project.lookup(m.container.self_ty(), m.name).iter().any(|f| {
            let o = f.member;
            o.params.len() == m.params.len()
                && o.is_static() == m.is_static()
                && o.params[i].ty.is_named("System", "Uri", 0)
                && o.params.iter().enumerate().all(|(j, p)| j == i || p.ty.same(m.params[j].ty))
        });
        if alternate {
            ctx.report("CA2234", name, format!("`{}` has a `Uri` overload; pass a `Uri`", m.name));
            let _ = node;
            return;
        }
    }
}

fn insecure_http_client<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let ty = ctx.model.converted(node);
    if !ty.is_named("System.Net.Http", "HttpClient", 0) {
        return;
    }
    let Some(handler) = arguments(node).first().copied().map(Node::unparen) else { return };
    let creation = |e: Node<'a>| e.is_any(&[Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression]);
    let local = cslint_rules_base::netsecurity::local_of(ctx, handler);
    let made = local.and_then(|l| l.decl.child(Field::Value)).map(Node::unparen).unwrap_or(handler);
    if !creation(made) || !ctx.model.ty(made).is_named("System.Net.Http", "HttpClientHandler", 0) {
        return;
    }
    let on = |v: &Node<'a>| ctx.model.constant(*v).and_then(Const::as_bool) != Some(false);
    let set = match local {
        Some(l) => {
            cslint_rules_base::netsecurity::possible_values(cslint_rules_base::netsecurity::stored(ctx, l, "CheckCertificateRevocationList", node), node)
        }
        None => made
            .child(Field::Initializer)
            .into_iter()
            .flat_map(|i| i.find_all(Kind::AssignmentExpression))
            .filter(|a| a.left().is_some_and(|l| l.text() == "CheckCertificateRevocationList"))
            .filter_map(Node::right)
            .map(|v| (v, true))
            .collect(),
    };
    // Off unless something turns it on.
    let settled = set.iter().any(|(_, certain)| *certain);
    if !set.iter().any(|(v, _)| on(v)) {
        ctx.report("CA5399", node, "Enable `CheckCertificateRevocationList` on the handler");
    } else if !settled || !set.iter().all(|(v, _)| on(v)) {
        ctx.report("CA5400", node, "`CheckCertificateRevocationList` stays off on some paths");
    }
}

fn console_text<'a>(ctx: &mut Ctx<'a, '_>, m: MemberRef<'a>, args: &[Node<'a>]) {
    for (a, p) in args.iter().zip(m.params) {
        // Parameter names only mean something on library APIs.
        let shown = !m.is_source() && m.attribute("ConditionalAttribute").is_none() && matches!(p.name, "text" | "message" | "caption")
            || p.attributes.iter().any(|x| x.is("LocalizableAttribute") && x.const_arg(0) == Some(&Const::Bool(true)))
            || m.container.is_named("System", "Console") && p.ty.is_string();
        let literal = a.kind().is_string_literal() && string(ctx, *a).is_some_and(|s| s.chars().any(char::is_alphabetic) || s.contains('{'));
        let exception = ctx.project.is_exception(m.container.self_ty());
        if shown && literal && !exception {
            ctx.report("CA1303", *a, "Text shown to users belongs in a resource");
        }
    }
}

/// Argument indices used by a composite format string; `None` when it does not parse.
fn placeholders(format: &str) -> Option<Vec<usize>> {
    let mut out = Vec::new();
    let mut chars = format.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
            }
            '}' if chars.peek() == Some(&'}') => {
                chars.next();
            }
            '}' => return None,
            '{' => {
                let mut item = String::new();
                loop {
                    match chars.next()? {
                        '}' => break,
                        '{' => return None,
                        other => item.push(other),
                    }
                }
                let index = item.split([',', ':']).next()?.trim_end();
                out.push(index.parse().ok()?);
            }
            _ => {}
        }
    }
    Some(out)
}

fn format_arguments<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>, m: MemberRef<'a>, args: &[Node<'a>]) {
    let Some(at) = m.params.iter().position(|p| p.name == "format" && p.ty.is(Special::String)) else { return };
    let rest = &m.params[at + 1..];
    let formats = !rest.is_empty() && rest.iter().all(|p| p.ty.is_object() || p.ty.element().is_some_and(Ty::is_object) || p.is_params());
    let Some(format) = args.get(at).and_then(|a| string(ctx, *a)).filter(|_| formats) else { return };
    let values = &args[at + 1..];
    // An array passed as the whole list hides how many values there are.
    if values.len() == 1 && ctx.model.ty(values[0]).element().is_some() {
        return;
    }
    let ok = placeholders(format).is_some_and(|used| used.iter().all(|i| *i < values.len()) && (0..values.len()).all(|i| used.contains(&i)));
    if !ok {
        ctx.report("CA2241", node, "The format string and the values do not match");
    }
}

/// A static field holding a SearchValues instance for a constant character set.
/// Fields that fixes of this file already add.
fn hoisted(ctx: &Ctx<'_, '_>) -> usize {
    ctx.fixes("CA1861") + ctx.fixes("CA1870")
}

fn hoist_search_values<'a>(ctx: &Ctx<'a, '_>, at: Node<'a>, source: &str) -> Vec<Edit> {
    if ctx.project.find_type("System.Buffers", "SearchValues", 1).is_none() {
        return vec![];
    }
    let Some(holder) = at.ancestors().find(|n| n.is_any(&[Kind::ClassDeclaration, Kind::StructDeclaration, Kind::RecordDeclaration])) else { return vec![] };
    let close = holder.last_leaf();
    if close.text() != "}" {
        return vec![];
    }
    let nl = ctx.file.newline();
    let indent = ctx.file.indent_at(holder.start());
    let step = if indent.starts_with('\t') { "\t" } else { "    " };
    let name = cslint_rules_base::edits::fresh_name_after(at, "values", hoisted(ctx));
    let field =
        format!("{indent}{step}private static readonly System.Buffers.SearchValues<char> {name} = System.Buffers.SearchValues.Create({source});{nl}{nl}");
    let line = ctx.file.line_range(close.line());
    let insert_at = if ctx.file.slice(line.clone()).trim_start().starts_with('}') { line.start } else { close.start() };
    vec![replace(at, name), insert(insert_at, field)]
}

/// A static field holding the array, so that calls share one instance.
fn hoist_array<'a>(ctx: &Ctx<'a, '_>, array: Node<'a>) -> Vec<Edit> {
    let Some(ty) = array.ty().filter(|_| array.is(Kind::ArrayCreationExpression) && array.child(Field::Initializer).is_some()) else { return vec![] };
    // Other parts of the type may use the name.
    let parted = ctx.model.enclosing_type(array).and_then(|t| t.decls.get()).is_none_or(|d| d.len() > 1);
    if parted || array.ancestors().any(|n| n.is(Kind::AttributeList)) {
        return vec![];
    }
    let Some(holder) = array.ancestors().find(|n| n.is_any(&[Kind::ClassDeclaration, Kind::StructDeclaration, Kind::RecordDeclaration])) else { return vec![] };
    // The initializer must mean the same at type scope.
    if array.walk().any(|n| n.is_any(&[Kind::This, Kind::Base]) || ctx.model.local(n).is_some() || ctx.model.member(n).is_some_and(|m| !m.is_static())) {
        return vec![];
    }
    let close = holder.last_leaf();
    if close.text() != "}" {
        return vec![];
    }
    let nl = ctx.file.newline();
    let indent = ctx.file.indent_at(holder.start());
    let step = if indent.starts_with('\t') { "\t" } else { "    " };
    let name = cslint_rules_base::edits::fresh_name_after(array, "values", hoisted(ctx));
    let field = format!("{indent}{step}private static readonly {} {name} = {};{nl}{nl}", ty.text(), array.text());
    let line = ctx.file.line_range(close.line());
    let at = if ctx.file.slice(line.clone()).trim_start().starts_with('}') { line.start } else { close.start() };
    vec![replace(array, name), insert(at, field)]
}

/// Arrays of constants passed to a method are created again on every call.
fn constant_arrays<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>, m: MemberRef<'a>, args: &[Node<'a>]) {
    if m.name.ends_with("IndexOfAny") || m.name.ends_with("IndexOfAnyExcept") {
        let long: Vec<Node<'a>> = args.iter().copied().filter(|a| string(ctx, *a).is_some_and(|s| s.len() > 5)).collect();
        for a in long {
            let mut edits = hoist_search_values(ctx, a, a.text());
            if !edits.is_empty() {
                if let Some(recv) = node.expr().filter(|c| c.is(Kind::MemberAccessExpression)).and_then(Node::expr).filter(|r| ctx.model.ty(*r).is_string()) {
                    edits.push(replace(recv, format!("{}.AsSpan()", recv.text())));
                }
            }
            ctx.report_fix("CA1870", a, "`SearchValues` searches for many characters faster", Safety::Suggestion, edits);
        }
    }
    // The array an extension method is called on counts as an argument too.
    let receiver = node.expr().filter(|e| m.is_extension() && e.is(Kind::MemberAccessExpression)).and_then(Node::expr);
    for a in args.iter().copied().chain(receiver) {
        let a = &a;
        if !a.is_any(&[Kind::ArrayCreationExpression, Kind::ImplicitArrayCreationExpression]) {
            continue;
        }
        let values: Vec<Node<'a>> = a.find(Kind::InitializerExpression).map(|i| i.named().collect()).unwrap_or_default();
        if values.is_empty() || !values.iter().all(|v| ctx.model.constant(*v).is_some()) {
            continue;
        }
        let once = node.ancestors().any(|n| n.is(Kind::FieldDeclaration) && n.has_modifier("static"));
        if !once {
            let edits = hoist_array(ctx, *a);
            ctx.report_fix("CA1861", *a, "This constant array is created on every call", Safety::Suggestion, edits);
        }
        if values.len() > 5 && (m.name.ends_with("IndexOfAny") || m.name.ends_with("IndexOfAnyExcept")) {
            let mut edits = hoist_search_values(ctx, *a, a.text());
            if !edits.is_empty() {
                if let Some(recv) = node.expr().filter(|c| c.is(Kind::MemberAccessExpression)).and_then(Node::expr).filter(|r| ctx.model.ty(*r).is_string()) {
                    edits.push(replace(recv, format!("{}.AsSpan()", recv.text())));
                }
            }
            ctx.report_fix("CA1870", *a, "`SearchValues` searches for many characters faster", Safety::Suggestion, edits);
        }
    }
}

fn properties<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(receiver)) = (ctx.model.member(node), node.expr()) else { return };
    let current_process = ctx.model.call(receiver).is_some_and(|c| c.is("System.Diagnostics", "Process", "GetCurrentProcess"));
    if current_process && m.name == "Id" && ctx.project.has_type("System.Environment") {
        ctx.report_fix("CA1837", node, "Use `Environment.ProcessId`", Safety::Safe, vec![replace(node, "System.Environment.ProcessId")]);
    }
    if m.name == "FileName" && receiver.is(Kind::MemberAccessExpression) || m.name == "FileName" && receiver.is(Kind::PostfixUnaryExpression) {
        let module = if receiver.is(Kind::PostfixUnaryExpression) { receiver.expr() } else { Some(receiver) };
        let main = module.filter(|x| ctx.model.member(*x).is_some_and(|p| p.name == "MainModule")).and_then(Node::expr);
        if main.and_then(|p| ctx.model.call(p)).is_some_and(|c| c.is("System.Diagnostics", "Process", "GetCurrentProcess")) {
            ctx.report_fix("CA1839", node, "Use `Environment.ProcessPath`", Safety::Safe, vec![replace(node, "System.Environment.ProcessPath")]);
        }
    }
    if m.name == "ManagedThreadId" && is_static_member(ctx, receiver, "System.Threading", "Thread", "CurrentThread") {
        ctx.report_fix(
            "CA1840",
            node,
            "Use `Environment.CurrentManagedThreadId`",
            Safety::Safe,
            vec![replace(node, "System.Environment.CurrentManagedThreadId")],
        );
    }
    let blocking = m.name == "Result" && m.container.is_named("System.Threading.Tasks", "Task");
    if blocking && node.ancestors().find(|a| a.kind().is_member_declaration() || a.kind().is_function_boundary()).is_some_and(|f| f.has_modifier("async")) {
        ctx.report("CA1849", node, "`Result` blocks; await the task");
    }
    if m.is("System.IO", "StreamReader", "EndOfStream") {
        let function = node.ancestors().find(|a| a.kind().is_member_declaration() || a.kind().is_function_boundary());
        if function.is_some_and(|f| f.has_modifier("async")) {
            ctx.report("CA2024", node, "`EndOfStream` blocks; test the result of `ReadLineAsync` for null");
        }
    }
}

/// `a.Equals(b, …IgnoreCase)` for `a.ToLower() == b.ToLower()`.
fn ignoring_case<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, l: Node<'a>, r: Node<'a>) -> Vec<Edit> {
    let cased = |n: Node<'a>| {
        let name = ctx.model.call(n).filter(|c| c.container.special == Special::String && c.params.is_empty())?.name;
        let from = n.expr()?.expr()?;
        name.starts_with("To").then(|| (from, name.ends_with("Invariant")))
    };
    let (a, b) = (cased(l), cased(r));
    let invariant = a.is_some_and(|x| x.1) || b.is_some_and(|x| x.1);
    let Some((first, _)) = a else { return vec![] };
    let second = b.map_or(r, |x| x.0);
    if second.is(Kind::NullLiteral) {
        return vec![];
    }
    let comparison = type_name(ctx, node, "System", "StringComparison");
    let culture = if invariant { "InvariantCultureIgnoreCase" } else { "CurrentCultureIgnoreCase" };
    let not = if node.op() == "!=" { "!" } else { "" };
    vec![replace(node, format!("{not}{}.Equals({}, {comparison}.{culture})", receiver(first), second.text()))]
}

fn comparisons<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(l), Some(r), op) = (node.left(), node.right(), node.op()) else { return };
    let substring = |n: Node<'a>| ctx.model.call(n).is_some_and(|c| c.container.special == Special::String && c.name == "Substring");
    match op {
        "==" | "!=" => {
            for (side, other) in [(l, r), (r, l)] {
                if string(ctx, other) == Some("") && ctx.model.ty(side).is_string() && ctx.model.constant(side).is_none() && !ctx.in_expression_tree(node) {
                    // `null` counts as empty for this, but not for the comparison.
                    let not = if op == "!=" { "!" } else { "" };
                    let edits = vec![replace(node, format!("{not}string.IsNullOrEmpty({})", side.unparen().text()))];
                    ctx.report_fix("CA1820", node, "Test the length instead of comparing with an empty string", Safety::Suggestion, edits);
                    break;
                }
            }
            let cased = |n: Node<'a>| {
                ctx.model.call(n).is_some_and(|c| {
                    c.container.special == Special::String && matches!(c.name, "ToLower" | "ToUpper" | "ToLowerInvariant" | "ToUpperInvariant")
                })
            };
            if cased(l) || cased(r) {
                ctx.report_fix("CA1862", node, "Compare with a `StringComparison` that ignores case", Safety::Suggestion, ignoring_case(ctx, node, l, r));
            }
            index_of_as_contains(ctx, node, l, r, -1);
        }
        ">=" => index_of_as_contains(ctx, node, l, r, 0),
        "+" => {
            let outermost = !node.outer_paren().parent().is_some_and(|p| p.is(Kind::BinaryExpression) && p.op() == "+");
            if outermost
                && ctx.model.ty(node).is_string()
                && ctx.model.constant(node).is_none()
                && (substring(l) || substring(r))
                && !ctx.in_expression_tree(node)
            {
                let edits = if ctx.project.has_type("System.MemoryExtensions") && ctx.model.ty(l).is_string() && ctx.model.ty(r).is_string() {
                    let operand = |e: Node<'a>| {
                        let un = e.unparen();
                        let call = (un.is(Kind::InvocationExpression)
                            && ctx.model.call(un).is_some_and(|m| m.name == "Substring" && m.container.special == Special::String))
                        .then_some(un);
                        if let Some(call) = call {
                            let receiver = call.expr().and_then(|x| x.expr());
                            let args: Vec<String> = call.args().filter_map(Node::expr).map(|a| a.text().to_string()).collect();
                            receiver.map(|r| format!("{}.AsSpan({})", r.text(), args.join(", ")))
                        } else {
                            Some(format!("({}).AsSpan()", e.text()))
                        }
                    };
                    match (operand(l), operand(r)) {
                        (Some(a), Some(b)) => vec![replace(node, format!("string.Concat({a}, {b})"))],
                        _ => vec![],
                    }
                } else {
                    vec![]
                };
                ctx.report_fix("CA1845", node, "`string.Concat` with spans avoids the substring", Safety::Safe, edits);
            }
        }
        _ => {}
    }
}

/// `s.IndexOf(x) >= 0` and `== -1`.
fn index_of_as_contains<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>, l: Node<'a>, r: Node<'a>, wanted: i128) {
    let Some(m) = ctx.model.call(l).filter(|c| c.container.special == Special::String && c.name == "IndexOf") else { return };
    if ctx.model.constant(r).and_then(Const::as_int) != Some(wanted) || node.op() == "!=" && wanted != -1 {
        return;
    }
    // The one-argument string overload is culture-sensitive, so only an explicit comparison or a `char` qualifies.
    let first = m.params.first().is_some_and(|p| p.ty.is(Special::Char));
    let compared = m.params.len() == 2 && m.params[1].ty.def().is_some_and(|d| d.name == "StringComparison");
    if compared || first && m.params.len() == 1 {
        let not = if node.op() == "==" { "!" } else { "" };
        let edits = match l.unparen().expr().and_then(Node::name).filter(|_| cslint_rules_base::edits::one_target(ctx) && ctx.project.has_type("System.Index"))
        {
            Some(n) => vec![
                Edit { range: node.start()..l.unparen().start(), text: not.into() },
                replace(n, "Contains"),
                Edit { range: l.unparen().end()..node.end(), text: String::new() },
            ],
            None => vec![],
        };
        ctx.report_fix("CA2249", node, "`Contains` says this directly", Safety::Safe, edits);
    }
}

fn thrown<'a>(body: Node<'a>) -> Option<Node<'a>> {
    let statement = if body.is(Kind::Block) {
        let mut inner = body.named();
        inner.next().filter(|_| inner.next().is_none())
    } else {
        Some(body)
    };
    statement.filter(|s| s.is(Kind::ThrowStatement)).and_then(Node::expr)
}

fn only_call<'a>(ctx: &Ctx<'a, '_>, body: Node<'a>) -> Option<(Node<'a>, MemberRef<'a>)> {
    let first = if body.is(Kind::Block) { body.named().next() } else { Some(body) };
    let e = first.filter(|s| s.is(Kind::ExpressionStatement)).and_then(Node::expr)?;
    ctx.model.call(e).map(|m| (e, m))
}

fn guards<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(c), Some(body)) = (node.condition().map(Node::unparen), node.child(Field::Consequence)) else { return };
    let plain = node.child(Field::Alternative).is_none();
    if let Some(exception) = thrown(body).filter(|_| plain) {
        let ty = ctx.model.ty(exception);
        let helper = |method: &str| ty.def().is_some_and(|d| !ctx.project.lookup(d.self_ty(), method).is_empty());
        if ty.is_named("System", "ArgumentOutOfRangeException", 0) && c.is(Kind::BinaryExpression) {
            let parameter = c.left().filter(|l| ctx.model.local(*l).is_some_and(|x| x.is_parameter()));
            let stable = |n: Node<'a>| n.is_any(&[Kind::Identifier, Kind::MemberAccessExpression]) || ctx.model.constant(n).is_some();
            let constant = c.right().filter(|r| stable(*r));
            let zero = constant.and_then(|r| ctx.model.constant(r)).is_some_and(Const::is_zero);
            let method = match c.op() {
                "==" if zero => "ThrowIfZero",
                "<" if zero => "ThrowIfNegative",
                "<=" if zero => "ThrowIfNegativeOrZero",
                "==" => "ThrowIfEqual",
                "<" => "ThrowIfLessThan",
                "<=" => "ThrowIfLessThanOrEqual",
                ">" => "ThrowIfGreaterThan",
                ">=" => "ThrowIfGreaterThanOrEqual",
                _ => "",
            };
            if let (Some(p), Some(limit)) = (parameter, constant.filter(|_| !method.is_empty() && helper(method))) {
                let unary = matches!(method, "ThrowIfZero" | "ThrowIfNegative" | "ThrowIfNegativeOrZero");
                let second = if unary { String::new() } else { format!(", {}", limit.text()) };
                let text = format!("ArgumentOutOfRangeException.{method}({}{second});", p.text());
                // Generic helpers use IComparable<T>, which need not agree with an overloaded
                // operator (or floating-point comparisons involving NaN).
                let parameter_ty = ctx.model.ty(p);
                let limit_ty = ctx.model.ty(limit);
                // Binary helpers infer one T for both arguments; C# comparison promotions do
                // not guarantee that generic type inference accepts the same operands.
                let compatible = parameter_ty.is_integral() && (unary || parameter_ty.same(limit_ty));
                // The helper names the argument after what it is given, so the exception must already say that.
                let named = matches!(arguments(exception)[..], [a] if string(ctx, a) == Some(p.text()));
                let edits =
                    if node.has_comments() || !named || !compatible || !cslint_rules_base::edits::one_target(ctx) { vec![] } else { vec![replace(node, text)] };
                ctx.report_fix("CA1512", node, format!("Use `{method}`"), Safety::Suggestion, edits);
            }
        }
        if ty.is_named("System", "ObjectDisposedException", 0) && helper("ThrowIf") && node.ancestors().any(|a| a.kind().is_type_declaration()) {
            let instance = node.ancestors().find(|a| a.kind().is_member_declaration()).is_some_and(|m| !m.has_modifier("static"));
            let null_object = if instance {
                Some("this".to_string())
            } else {
                let stable = |e: Node<'a>| e.is_any(&[Kind::Identifier, Kind::MemberAccessExpression]) && ctx.model.ty(e).is_reference_type();
                if c.is(Kind::BinaryExpression) && c.op() == "==" {
                    let (l, r) = (c.left(), c.right());
                    let is_null = |e: Option<Node<'a>>| e.is_some_and(|e| ctx.model.constant(e) == Some(&Const::Null));
                    match (l, r) {
                        (Some(a), Some(b)) if is_null(Some(b)) => Some(a),
                        (Some(a), Some(b)) if is_null(Some(a)) => Some(b),
                        _ => None,
                    }
                    .filter(|e| stable(*e))
                    .map(|e| e.unparen().text().to_string())
                } else if c.is(Kind::IsPatternExpression) && c.child(Field::Pattern).is_some_and(|p| p.is(Kind::ConstantPattern) && p.text() == "null") {
                    c.expr().filter(|e| stable(*e)).map(|e| e.unparen().text().to_string())
                } else {
                    None
                }
            };
            let plain = null_object.is_some() && arguments(exception).len() == 1 && !node.has_comments() && cslint_rules_base::edits::one_target(ctx);
            let text = format!(
                "{}.ThrowIf({}, {});",
                cslint_rules_base::edits::type_name(ctx, node, "System", "ObjectDisposedException"),
                c.text(),
                null_object.unwrap_or_else(|| "this".to_string())
            );
            let edits = if plain { vec![replace(node, text)] } else { vec![] };
            ctx.report_fix("CA1513", node, "Use `ObjectDisposedException.ThrowIf`", Safety::Suggestion, edits);
        }
    }
    // `if (map.ContainsKey(k)) map.Remove(k);` and the set forms.
    let negated = c.is(Kind::PrefixUnaryExpression) && c.op() == "!";
    let test = if negated { c.expr().map_or(c, Node::unparen) } else { c };
    let (Some(looked), Some((call, act))) = (ctx.model.call(test), only_call(ctx, body)) else { return };
    let receiver = |n: Node<'a>| n.expr().filter(|e| e.is(Kind::MemberAccessExpression)).and_then(Node::expr);
    let same = receiver(test).zip(receiver(call)).is_some_and(|(a, b)| a.same_code(b))
        && arguments(test).first().zip(arguments(call).first()).is_some_and(|(a, b)| a.same_code(*b));
    if !same {
        return;
    }
    let set = looked.container.name.ends_with("Set") && looked.name == "Contains";
    if !negated && plain && looked.name == "ContainsKey" && act.name == "Remove" {
        ctx.report_fix(
            "CA1853",
            test,
            "`Remove` already does nothing for a missing key",
            Safety::Safe,
            call.parent().map(|s| replace(node, s.text())).into_iter().collect(),
        );
    }
    if set && (negated && act.name == "Add" || !negated && act.name == "Remove") {
        ctx.report_fix(
            "CA1868",
            test,
            format!("`{}` already tells whether the item was there", act.name),
            Safety::Safe,
            if plain { call.parent().map(|s| replace(node, s.text())).into_iter().collect() } else { vec![] },
        );
    }
}

fn weak_lock<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(e) = node.expr().or_else(|| node.condition()).map(Node::unparen) else { return };
    let shared = e.is(Kind::This) || e.is(Kind::TypeofExpression) || e.kind().is_string_literal() || ctx.model.ty(e).is_string();
    if shared {
        ctx.report("CA2002", e, "Other code can lock the same object");
    }
}

fn stack_in_loop<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let looped = node.ancestors().take_while(|a| !a.kind().is_function_boundary() && !a.kind().is_member_declaration()).any(|a| a.kind().is_loop());
    // Allocations right before leaving the loop happen once.
    let leaves = node
        .ancestors()
        .take_while(|a| !a.kind().is_loop())
        .any(|a| a.is(Kind::Block) && a.named().last().is_some_and(|l| l.is_any(&[Kind::BreakStatement, Kind::ReturnStatement])));
    if looped && !leaves {
        ctx.report("CA2014", node, "Stack memory is only released when the method returns");
    }
}

fn native_int_cast<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(operand) = node.expr() else { return };
    let written = ctx.model.local(operand).and_then(|l| l.decl.ty()).or_else(|| ctx.model.member(operand).and_then(|m| m.decl).and_then(Node::ty));
    if written.is_some_and(|t| matches!(t.text(), "IntPtr" | "UIntPtr")) && ctx.model.ty(node).is(Special::Int32) {
        ctx.report("CA2020", node, "This conversion no longer throws on overflow");
    }
}

fn argument_exception<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let ty = ctx.model.ty(node);
    let Some(def) =
        ty.def().filter(|d| d.namespace == "System" && matches!(d.name, "ArgumentException" | "ArgumentNullException" | "ArgumentOutOfRangeException"))
    else {
        return;
    };
    let Some(m) = ctx.model.call(node).or_else(|| ctx.model.member(node)) else { return };
    let owner =
        node.ancestors().find(|a| a.is_any(&[Kind::MethodDeclaration, Kind::LocalFunctionStatement, Kind::ConstructorDeclaration, Kind::IndexerDeclaration]));
    let mut names: Vec<&str> = owner.into_iter().flat_map(Node::params).filter_map(Node::name).map(Node::text).collect();
    if node.ancestor(Kind::AccessorDeclaration).is_some() {
        names.push("value");
    }
    if names.is_empty() {
        return;
    }
    if arguments(node).is_empty() {
        ctx.report("CA2208", node, format!("Say which argument the `{}` is about", def.name));
    }
    for (a, p) in arguments(node).iter().zip(m.params) {
        let Some(value) = a.kind().is_string_literal().then(|| string(ctx, *a)).flatten() else { continue };
        let is_name = names.contains(&value);
        if p.name == "paramName" && !is_name {
            ctx.report("CA2208", node, format!("`{value}` is not a parameter of this method"));
        }
        if p.name == "message" && is_name {
            // Turned around, both are where they belong.
            let edits = match arguments(node)[..] {
                [name, message] if string(ctx, message).is_some_and(|s| !names.contains(&s)) => {
                    vec![replace(name, message.text()), replace(message, name.text())]
                }
                _ => vec![],
            };
            ctx.report_fix("CA2208", node, format!("`{}` takes a message before the parameter name", def.name), Safety::Suggestion, edits);
        }
    }
}

fn fields<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !node.parent().and_then(Node::parent).is_some_and(|h| h.is(Kind::FieldDeclaration)) {
        return;
    }
    let (Some(m), Some(name)) = (ctx.model.member_at(node), node.name()) else { return };
    let thread_static = m.attribute("ThreadStaticAttribute").is_some();
    if thread_static && node.child(Field::Value).is_some() {
        ctx.report("CA2019", node.child(Field::Value).unwrap_or(node), format!("Only the first thread sees this value of `{}`", m.name));
    }
    if thread_static && !m.is_static() {
        ctx.report("CA2259", name, "`[ThreadStatic]` does nothing on an instance field");
    }
    let used = ctx.usage.member(m);
    let private = m.access == cslint_lint::semantic::symbol::Access::Private
        && !m.is_const()
        && m.attributes().iter().all(|a| a.is("ThreadStaticAttribute"))
        && m.container.attribute("InlineArrayAttribute").is_none();
    if private && used.reads + used.writes == 0 && !used.by_ref && !ctx.usage.may_mean(m.name) && m.container.attribute("StructLayoutAttribute").is_none() {
        ctx.report_fix("CA1823", name, format!("Nothing reads `{}`", m.name), Safety::Safe, without_field(ctx, node));
    }
}

fn native<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(name)) = (ctx.model.member_at(node), node.name()) else { return };
    if m.attribute("ModuleInitializerAttribute").is_some() && !ctx.project.info.is_executable {
        let at = node.descendants().find(|n| n.is(Kind::Attribute)).unwrap_or(name);
        ctx.report("CA2255", at, "A library should not run code on load");
    }
    let import = m.attribute("DllImportAttribute");
    if (import.is_some() || m.attribute("LibraryImportAttribute").is_some()) && m.attribute("DefaultDllImportSearchPathsAttribute").is_none() {
        ctx.report("CA5392", name, "Say where the library may be loaded from with `DefaultDllImportSearchPaths`");
    }
    let Some(import) = import else { return };
    let unicode = import.named_arg("CharSet").is_some_and(|v| matches!(v, cslint_lint::semantic::symbol::AttrValue::Const(c) if c.as_int() == Some(3)));
    let mut marshalled = false;
    for p in m.params {
        let marked = p.attributes.iter().any(|a| a.is("MarshalAsAttribute"));
        let at = p.decl.and_then(Node::name).unwrap_or(name);
        if p.ty.is_named("System.Text", "StringBuilder", 0) {
            ctx.report("CA1838", at, "A `StringBuilder` parameter is copied twice");
            marshalled |= !marked && !unicode;
        }
        if p.ty.is_string() {
            marshalled |= !marked && !unicode;
            if p.attributes.iter().any(|a| a.is("OutAttribute")) && !p.by_ref() {
                ctx.report("CA1417", at, "Interned strings must not be written to");
            }
        }
    }
    if marshalled {
        let attr = node.descendants().find(|n| n.is(Kind::Attribute) && n.name().is_some_and(|x| x.text().ends_with("DllImport")));
        let at = attr.unwrap_or(name);
        let edits = attr
            .filter(|_| import.named_arg("CharSet").is_none())
            .and_then(|a| a.find(Kind::AttributeArgumentList))
            .and_then(|list| {
                let close = list.last_leaf();
                (close.text() == ")").then(|| vec![insert(close.start(), ", CharSet = System.Runtime.InteropServices.CharSet.Unicode")])
            })
            .unwrap_or_default();
        ctx.report_fix("CA2101", at, "Say how strings are marshalled", Safety::Suggestion, edits);
    }
}

fn types<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(t), Some(name)) = (ctx.model.type_at(node), node.name()) else { return };
    if t.decls.get().and_then(|d| d.first()) != Some(&node) {
        return;
    }
    let overrides_equals = t.members().named("Equals").iter().any(|m| m.is_override() && m.params.len() == 1 && m.params[0].ty.is_object());
    let equatable = ctx.project.implements(t.self_ty(), "System", "IEquatable", 1).is_some();
    if !t.is_record() {
        if t.is_struct() && overrides_equals && !equatable && !t.flags.has(Flags::REF_LIKE) {
            let own = format!("{}{}", name.text(), node.child(Field::TypeParameters).map_or("", Node::text));
            let interface = format!("System.IEquatable<{own}>");
            let mut edits = match node.find(Kind::BaseList) {
                Some(list) => list.named().last().map(|last| vec![insert(last.end(), format!(", {interface}"))]),
                None => node
                    .child(Field::Parameters)
                    .or_else(|| node.child(Field::TypeParameters))
                    .or(Some(name))
                    .map(|at| vec![insert(at.end(), format!(" : {interface}"))]),
            }
            .unwrap_or_default();
            let typed =
                t.members().named("Equals").iter().any(|m| m.decl.is_some() && m.params.len() == 1 && m.params[0].ty.strip_nullable().same(t.self_ty()));
            let mut ok = !edits.is_empty();
            if !typed {
                let method = format!("public bool Equals({own} other) => Equals((object)other);");
                let added = cslint_rules_base::edits::new_members(ctx, node, &[method]);
                ok &= !added.is_empty();
                edits.extend(added);
            }
            let message = format!("`{}` overrides `Equals`; implement `IEquatable<{}>`", t.name, t.name);
            ctx.report_fix("CA1066", name, message, Safety::Safe, if ok { edits } else { vec![] });
        }
        let own = t.interfaces().iter().any(|i| i.is_named("System", "IEquatable", 1) && i.args().first().is_some_and(|a| a.same(t.self_ty())));
        if own && !overrides_equals {
            // An explicit implementation would not be found: the new method would call itself.
            let typed = t
                .members()
                .named("Equals")
                .iter()
                .any(|m| m.decl.is_some_and(|d| d.has_modifier("public")) && m.params.len() == 1 && m.params[0].ty.strip_nullable().same(t.self_ty()));
            let optional = if ctx.project.nullable_at(ctx.file, name.start()).annotations { "?" } else { "" };
            let own = format!("{}{}", name.text(), node.child(Field::TypeParameters).map_or("", Node::text));
            let member = format!("public override bool Equals(object{optional} obj) => obj is {own} other && Equals(other);");
            let edits =
                if typed && !own.contains('[') && !t.flags.has(Flags::REF_LIKE) { cslint_rules_base::edits::new_members(ctx, node, &[member]) } else { vec![] };
            ctx.report_fix("CA1067", name, "`Equals(object)` should agree with `IEquatable<T>`", Safety::Suggestion, edits);
        }
    }
    if !t.is_class() || t.is_static() || t.is_abstract() || t.is_externally_visible() || !t.attributes().is_empty() {
        return;
    }
    let u = ctx.usage.ty(t);
    let framework = ctx.project.base_chain(t.self_ty()).filter_map(Ty::def).any(|b| b.name == "Attribute");
    let entry = t.members().all.iter().any(|m| m.is_static() && m.name == "Main" && m.kind == MemberKind::Method);
    let statics = !t.members().all.is_empty() && t.members().all.iter().all(|m| m.is_static() || m.is_const());
    if u.created == 0
        && u.derived == 0
        && !u.bound
        && !framework
        && !entry
        && !statics
        && !t.nested().iter().any(|n| n.access == cslint_lint::semantic::symbol::Access::Public)
    {
        ctx.report("CA1812", name, format!("`{}` is never instantiated", t.name));
    }
}

/// Options built for one call throw away the metadata the serializer cached in them.
fn serializer_options<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !ctx.model.ty(node).is_named("System.Text.Json", "JsonSerializerOptions", 0) {
        return;
    }
    let serializes = |argument: Node<'a>| {
        let call = argument.parent().filter(|a| a.is(Kind::Argument)).and_then(|a| a.parent()?.parent());
        call.and_then(|c| ctx.model.call(c)).is_some_and(|m| m.container.is_named("System.Text.Json", "JsonSerializer"))
    };
    let local = node.parent().filter(|p| p.is(Kind::VariableDeclarator)).and_then(|p| ctx.model.declared(p));
    let used_once = local.is_some_and(|l| ctx.model.nodes().any(|(n, i)| n.is(Kind::Identifier) && i.sym == Sym::Local(l) && serializes(n)));
    let repeatable = node.ancestors().any(|a| a.is_any(&[Kind::MethodDeclaration, Kind::LocalFunctionStatement]));
    if repeatable && (serializes(node) || used_once) {
        ctx.report("CA1869", node, "Cache these options and reuse them");
    }
}

fn base_dispose<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(name)) = (ctx.model.member_at(node), node.name()) else { return };
    if !m.is_override() || m.name != "Dispose" || node.body().is_none() && !node.has(Kind::ArrowExpressionClause) {
        return;
    }
    let calls_base = node.walk().any(|n| {
        n.is(Kind::InvocationExpression)
            && n.expr().is_some_and(|e| {
                e.is(Kind::MemberAccessExpression) && e.expr().is_some_and(|b| b.is(Kind::Base)) && e.name().is_some_and(|x| x.text() == "Dispose")
            })
    });
    if !calls_base && ctx.project.implements(m.container.self_ty(), "System", "IDisposable", 0).is_some() {
        ctx.report("CA2215", name, "Call `base.Dispose` so the base class releases its resources");
    }
}
