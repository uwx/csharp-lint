//! Better or safer ways to use framework APIs.
use cslint_lint::semantic::bind::Sym;
use cslint_lint::semantic::symbol::{Const, MemberRef, Special};
use cslint_lint::semantic::ty::Ty;
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx, Edit, Safety, replace};
use cslint_rules_base::edits::receiver;

pub const CHECKS: &[Check] = &[
    Check { ids: &["CA1031"], kinds: &[Kind::CatchClause], run: general_catch },
    Check { ids: &["CA2219"], kinds: &[Kind::ThrowStatement], run: throw_in_finally },
    Check { ids: &["CA2201", "CA5350", "CA5351", "CA5394"], kinds: &[Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression], run: creations },
    Check { ids: &["CA1834", "CA1841", "CA1847", "CA1860", "CA5350", "CA5351", "CA5394"], kinds: &[Kind::InvocationExpression], run: calls },
    Check { ids: &["CA1827", "CA1836", "CA2242", "CA1858"], kinds: &[Kind::BinaryExpression], run: comparisons },
    Check {
        ids: &["CA2007"],
        kinds: &[Kind::AwaitExpression, Kind::LocalDeclarationStatement, Kind::ForeachStatement, Kind::UsingStatement],
        run: configure_await,
    },
    Check { ids: &["CA2245"], kinds: &[Kind::AssignmentExpression], run: property_self_assignment },
    Check { ids: &["CA1814"], kinds: &[Kind::ArrayCreationExpression, Kind::VariableDeclarator], run: multidimensional },
    Check { ids: &["CA1510"], kinds: &[Kind::IfStatement], run: null_guard },
];

fn general_catch<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(keyword) = node.find(Kind::KwCatch) else { return };
    let ty = node.find(Kind::CatchDeclaration).and_then(Node::ty).map(|t| ctx.model.ty(t));
    let general = ty.is_none_or(|t| t.is(Special::Exception) || t.is_named("System", "SystemException", 0));
    let rethrows = node.body().is_some_and(|b| b.walk_same_function().any(|n| n.is(Kind::ThrowStatement)));
    if general && !rethrows && !node.has(Kind::CatchFilterClause) {
        ctx.report("CA1031", keyword, "This hides every failure, including bugs; catch what you can handle");
    }
}

fn throw_in_finally<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let guarded = node
        .ancestors()
        .take_while(|a| !a.kind().is_function_boundary() && !a.kind().is_member_declaration())
        .find(|a| a.is_any(&[Kind::FinallyClause, Kind::TryStatement]));
    if guarded.is_some_and(|g| g.is(Kind::FinallyClause)) {
        ctx.report("CA2219", node, "Throwing here replaces the exception that is already on its way");
    }
}

/// Weak (`CA5350`) and broken (`CA5351`) algorithms by type name.
fn weak_algorithm<'a>(ty: Ty<'a>) -> Option<&'static str> {
    let def = ty.def().filter(|d| d.namespace == "System.Security.Cryptography")?;
    ["SHA1", "TripleDES", "HMACSHA1", "RIPEMD160", "HMACRIPEMD160"]
        .iter()
        .find(|n| def.name.starts_with(**n))
        .map(|_| "CA5350")
        .or_else(|| ["MD5", "DES", "RC2", "HMACMD5"].iter().find(|n| def.name.starts_with(**n)).map(|_| "CA5351"))
}

fn creations<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let ty = ctx.model.ty(node);
    let Some(def) = ty.def() else { return };
    let thrown = node.outer_paren().parent().is_some_and(|p| p.is_any(&[Kind::ThrowStatement, Kind::ThrowExpression]));
    let reserved = [
        "Exception",
        "ApplicationException",
        "SystemException",
        "ExecutionEngineException",
        "IndexOutOfRangeException",
        "NullReferenceException",
        "OutOfMemoryException",
        "AccessViolationException",
    ];
    if thrown && def.namespace == "System" && reserved.contains(&def.name) {
        ctx.report("CA2201", node, format!("`{}` says nothing about what went wrong", def.name));
    }
    if let Some(id) = weak_algorithm(ty) {
        ctx.report(id, node, format!("`{}` no longer protects data", def.name));
    }
}

fn receiver_and_name<'a>(call: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    let callee = call.expr().filter(|c| c.is(Kind::MemberAccessExpression))?;
    Some((callee.expr()?, callee.name()?))
}

/// The one-character string constant as a char literal.
fn as_char<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> Option<String> {
    let Some(Const::Str(s)) = ctx.model.constant(node).filter(|_| node.is(Kind::StringLiteral)) else { return None };
    if s.encode_utf16().count() != 1 {
        return None;
    }
    let inner = node.text().strip_prefix('"')?.strip_suffix('"')?;
    Some(match inner {
        "'" => "'\\''".into(),
        "\\\"" => "'\"'".into(),
        other => format!("'{other}'"),
    })
}

fn is_enumerable_call<'a>(m: MemberRef<'a>, name: &str, params: usize) -> bool {
    m.is("System.Linq", "Enumerable", name) && m.params.len() == params
}

/// `Count`, `Length` or `IsEmpty` when the type has it as a cheap property.
fn size_property<'a>(ctx: &Ctx<'a, '_>, ty: Ty<'a>) -> Option<&'static str> {
    if ty.element().is_some() {
        return Some("Length");
    }
    ["Count", "Length"].into_iter().find(|n| ctx.project.lookup(ty, n).first().is_some_and(|f| f.member.is_property() && f.ty().is(Special::Int32)))
}

fn calls<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    let args: Vec<Node<'a>> = node.args().filter_map(Node::expr).collect();
    if m.is_static() && matches!(m.name, "Create" | "HashData") {
        if let Some(id) = weak_algorithm(m.container.self_ty()) {
            ctx.report(id, node, format!("`{}` no longer protects data", m.container.name));
        }
    }
    if m.container.is_named("System", "Random") && !m.is_static() && m.name.starts_with("Next") {
        ctx.report("CA5394", node, "`Random` is predictable; use `RandomNumberGenerator` where that matters");
    }
    let Some((receiver, name)) = receiver_and_name(node) else { return };
    if m.is("System.Text", "StringBuilder", "Append") && m.params.len() == 1 && m.params[0].ty.is_string() {
        if let Some(c) = args.first().and_then(|a| as_char(ctx, *a)) {
            ctx.report_fix("CA1834", node, "Append a `char`", Safety::Safe, vec![replace(args[0], c)]);
        }
    }
    let comparison = m.params.get(1).is_none_or(|p| p.ty.def().is_some_and(|d| d.name == "StringComparison"));
    let ordinal = args.get(1).is_none_or(|a| ctx.model.member(*a).is_some_and(|c| c.name == "Ordinal"));
    if m.container.special == Special::String && m.name == "Contains" && m.params.len() <= 2 && m.params[0].ty.is_string() && comparison && ordinal {
        if let Some(c) = args.first().and_then(|a| as_char(ctx, *a)) {
            ctx.report_fix("CA1847", args[0], "Search for a `char`", Safety::Safe, vec![replace(args[0], c)]);
        }
    }
    if m.name == "Contains" && args.len() == 1 {
        // `dictionary.Keys.Contains(x)`.
        if let Some((dictionary, part)) = Some(receiver).filter(|r| r.is(Kind::MemberAccessExpression)).and_then(|r| Some((r.expr()?, r.name()?))) {
            let ty = ctx.model.ty(dictionary);
            let method = match part.text() {
                "Keys" => "ContainsKey",
                "Values" => "ContainsValue",
                _ => return,
            };
            let is_map = ctx.project.implements(ty, "System.Collections.Generic", "IDictionary", 2).is_some()
                || ctx.project.implements(ty, "System.Collections.Generic", "IReadOnlyDictionary", 2).is_some();
            if is_map && !ctx.project.lookup(ty, method).is_empty() {
                let edit = Edit { range: part.start()..name.end(), text: method.into() };
                ctx.report_fix("CA1841", node, format!("Call `{method}`"), Safety::Safe, vec![edit]);
            }
        }
    }
    if is_enumerable_call(m, "Any", 1) && args.is_empty() {
        let ty = ctx.model.ty(receiver);
        if let Some(size) = size_property(ctx, ty) {
            let negated = node.parent().filter(|p| p.is(Kind::PrefixUnaryExpression) && p.op() == "!");
            let text = format!("{}.{size} {} 0", receiver.text(), if negated.is_some() { "==" } else { "!=" });
            let whole = negated.unwrap_or(node);
            // Tighter neighbours would tear the comparison apart.
            let safe = whole.parent().is_none_or(|p| {
                !p.is_any(&[Kind::ExpressionStatement, Kind::ForStatement])
                    && !p.is_any(&[Kind::PrefixUnaryExpression, Kind::MemberAccessExpression, Kind::CastExpression])
                    && !(p.is(Kind::BinaryExpression) && !matches!(p.op(), "&&" | "||"))
            });
            ctx.report_fix("CA1860", node, format!("Compare `{size}` with 0"), Safety::Safe, if safe { vec![replace(whole, text)] } else { vec![] });
        }
    }
}

fn comparisons<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(l), Some(r)) = (node.left(), node.right()) else { return };
    let op = node.op();
    if matches!(op, "==" | "!=" | "<" | ">" | "<=" | ">=") {
        for side in [l, r] {
            let nan = ctx.model.member(side).is_some_and(|m| m.name == "NaN" && matches!(m.container.special, Special::Double | Special::Single));
            if nan {
                let other = if side == l { r } else { l };
                // The comparison happens in the wider of the two types.
                let single = [side, other].iter().all(|n| ctx.model.ty(*n).is(Special::Single));
                let ty = if single { "float" } else { "double" };
                let edits = match op {
                    "==" => vec![replace(node, format!("{ty}.IsNaN({})", other.text()))],
                    "!=" => vec![replace(node, format!("!{ty}.IsNaN({})", other.text()))],
                    _ => vec![],
                };
                ctx.report_fix("CA2242", node, "Nothing compares equal to NaN, not even NaN", Safety::Suggestion, edits);
                return;
            }
        }
    }
    // `x.Count() > 0` and friends, constant on the right.
    let Some(value) = ctx.model.constant(r).and_then(Const::as_int) else { return };
    let wants_any = match (op, value) {
        (">" | "!=", 0) | (">=", 1) => true,
        ("==" | "<=", 0) | ("<", 1) => false,
        _ => return,
    };
    let bang = if wants_any { "" } else { "!" };
    if let Some(m) = ctx.model.call(l).filter(|_| l.is(Kind::InvocationExpression)) {
        let Some((receiver, name)) = receiver_and_name(l) else { return };
        let counts = m.is("System.Linq", "Enumerable", "Count") || m.is("System.Linq", "Enumerable", "LongCount");
        if counts && (l.args().next().is_some() || size_property(ctx, ctx.model.ty(receiver)).is_none()) {
            let arguments = l.child(Field::Arguments).map_or("()", Node::text);
            let text = format!("{bang}{}{}Any{arguments}", receiver.text(), ctx.file.slice(receiver.end()..name.start()));
            ctx.report_fix("CA1827", l, "`Any()` stops at the first element", Safety::Safe, vec![replace(node, text)]);
        }
        if m.container.special == Special::String && m.name == "IndexOf" && value == 0 && matches!(op, "==" | "!=") && l.args().count() <= 2 {
            let arguments = l.child(Field::Arguments).map_or("()", Node::text);
            let bang = if op == "==" { "" } else { "!" };
            ctx.report_fix(
                "CA1858",
                node,
                "`StartsWith` does not search the rest of the string",
                Safety::Safe,
                vec![replace(node, format!("{bang}{}.StartsWith{arguments}", receiver.text()))],
            );
        }
        return;
    }
    if l.is(Kind::MemberAccessExpression) && l.name().is_some_and(|n| n.text() == "Count") {
        let Some(receiver) = l.expr() else { return };
        let ty = ctx.model.ty(receiver);
        let has_is_empty = ctx.project.lookup(ty, "IsEmpty").first().is_some_and(|f| f.member.is_property() && !f.member.is_static() && f.ty().is_bool());
        if has_is_empty {
            let bang = if wants_any { "!" } else { "" };
            ctx.report_fix("CA1836", node, "Ask for `IsEmpty`", Safety::Safe, vec![replace(node, format!("{bang}{}.IsEmpty", receiver.text()))]);
        }
    }
}

fn configure_await<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.is_any(&[Kind::LocalDeclarationStatement, Kind::UsingStatement]) {
        // `await using var x = ...;` awaits the disposal.
        let value = node.find(Kind::VariableDeclaration).and_then(|d| d.find(Kind::VariableDeclarator)).and_then(|d| d.child(Field::Value));
        if let Some(v) = value.filter(|v| {
            // `await x.ConfigureAwait(false)` configures getting the value, not disposing it.
            let configured = v.is(Kind::InvocationExpression) && v.expr().and_then(Node::name).is_some_and(|n| n.text() == "ConfigureAwait");
            node.has(Kind::KwAwait) && !configured
        }) {
            ctx.report("CA2007", v, "Decide with `ConfigureAwait` whether disposal resumes on the captured context");
        }
        return;
    }
    if node.is(Kind::ForeachStatement) {
        let stream = node.expr().filter(|e| node.has(Kind::KwAwait) && ctx.model.ty(*e).is_named("System.Collections.Generic", "IAsyncEnumerable", 1));
        if let Some(e) = stream {
            ctx.report_fix(
                "CA2007",
                e,
                "Decide with `ConfigureAwait` whether to resume on the captured context",
                Safety::Suggestion,
                vec![Edit { range: e.range(), text: format!("{}.ConfigureAwait(false)", receiver(e)) }],
            );
        }
        return;
    }
    let Some(e) = node.expr() else { return };
    if matches!(ctx.model.ty(e).special(), Special::Task | Special::TaskT | Special::ValueTask | Special::ValueTaskT) {
        ctx.report_fix(
            "CA2007",
            e,
            "Decide with `ConfigureAwait` whether to resume on the captured context",
            Safety::Suggestion,
            vec![Edit { range: e.range(), text: format!("{}.ConfigureAwait(false)", receiver(e)) }],
        );
    }
}

fn property_self_assignment<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(l), Some(r)) = (node.left(), node.right()) else { return };
    if node.op() != "=" || node.parent_kind() == Kind::InitializerExpression {
        return;
    }
    let same = matches!((ctx.model.sym(l), ctx.model.sym(r)), (Sym::Member(a), Sym::Member(b)) if a == b && a.is_property());
    let bare = |n: Node<'a>| n.is(Kind::Identifier) || n.is(Kind::MemberAccessExpression) && n.expr().is_some_and(|e| e.is(Kind::This));
    if same && (l.same_code(r) || bare(l) && bare(r)) {
        ctx.report("CA2245", node, format!("`{}` is assigned to itself", l.text()));
    }
}

fn multidimensional<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let ty =
        if node.is(Kind::VariableDeclarator) { ctx.model.member_at(node).map_or_else(|| Ty::error(ctx.project.world), |m| m.ty) } else { ctx.model.ty(node) };
    if let cslint_lint::semantic::ty::TyKind::Array(_, rank) = ty.kind {
        if rank > 1 {
            ctx.report("CA1814", node, "Jagged arrays waste no space on short rows");
        }
    }
}

/// `if (x == null) throw new ArgumentNullException(nameof(x));`
fn null_guard<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let helper = ctx.project.find_type("System", "ArgumentNullException", 0).is_some_and(|t| !t.members().named("ThrowIfNull").is_empty());
    let (Some(c), Some(body)) = (node.condition(), node.child(Field::Consequence)) else { return };
    if !helper || node.child(Field::Alternative).is_some() {
        return;
    }
    let subject = match c.kind() {
        Kind::BinaryExpression if c.op() == "==" && c.right().is_some_and(|r| r.is(Kind::NullLiteral)) => c.left(),
        Kind::IsPatternExpression if c.child(Field::Pattern).is_some_and(|p| p.text() == "null") => c.expr(),
        _ => None,
    };
    let statement = if body.is(Kind::Block) { body.named().next().filter(|_| body.named().count() == 1) } else { Some(body) };
    let thrown = statement.filter(|s| s.is(Kind::ThrowStatement)).and_then(Node::expr);
    let (Some(subject), Some(thrown)) = (subject.filter(|s| s.is(Kind::Identifier)), thrown) else { return };
    let args: Vec<Node<'a>> = thrown.args().filter_map(Node::expr).collect();
    let names_subject = matches!(args[..], [a] if ctx.model.constant(a).and_then(Const::as_str) == Some(subject.text()));
    let parameter = ctx.model.local(subject).is_some_and(|l| l.is_parameter() && !l.ty.is_value_type());
    if ctx.model.ty(thrown).is_named("System", "ArgumentNullException", 0) && names_subject && parameter {
        let text = format!("ArgumentNullException.ThrowIfNull({});", subject.text());
        let edits = if cslint_rules_base::edits::one_target(ctx) { vec![replace(node, text)] } else { vec![] };
        ctx.report_fix("CA1510", node, "Use the throw helper", Safety::Safe, edits);
    }
}
