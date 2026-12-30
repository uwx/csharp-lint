//! Small ReSharper findings about null checks, logging templates, shifts and annotated declarations.
use cslint_lint::semantic::symbol::{Const, MemberRef};
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx, Safety, insert, replace};

pub const CHECKS: &[Check] = &[
    Check { ids: &["UseThrowIfNullMethod"], kinds: &[Kind::IfStatement], run: throw_if_null },
    Check { ids: &["NullableWarningSuppressionIsUsed"], kinds: &[Kind::PostfixUnaryExpression], run: suppression },
    Check { ids: &["DuplicateItemInLoggerTemplate", "StructuredMessageTemplateProblem"], kinds: &[Kind::InvocationExpression], run: message_template },
    Check { ids: &["ShiftExpressionResultEqualsZero", "SpecifyStringComparison"], kinds: &[Kind::BinaryExpression], run: binary },
    Check { ids: &["LambdaExpressionMustBeStatic"], kinds: &[Kind::LambdaExpression], run: static_lambda },
    Check { ids: &["ServiceContractWithoutOperations"], kinds: &[Kind::InterfaceDeclaration], run: empty_contract },
    Check { ids: &["ConstructorWithMustDisposeResourceAttributeBaseIsNotAnnotated"], kinds: &[Kind::ConstructorDeclaration], run: unannotated_constructor },
];

fn throw_if_null<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let helper = ctx.project.find_type("System", "ArgumentNullException", 0).is_some_and(|t| !t.members().named("ThrowIfNull").is_empty());
    let (Some(c), Some(body)) = (node.condition().map(Node::unparen), node.child(Field::Consequence)) else { return };
    // Without nullable annotations ReSharper leaves these checks alone.
    if !helper || !ctx.model.nullable_at(node).annotations || node.child(Field::Alternative).is_some() {
        return;
    }
    let null = |n: &Node<'a>| n.is(Kind::NullLiteral);
    let pair = |a: Option<Node<'a>>, b: Option<Node<'a>>| match (a, b) {
        (Some(a), Some(b)) if null(&b) => Some(a),
        (Some(a), Some(b)) if null(&a) => Some(b),
        _ => None,
    };
    let subject = match c.kind() {
        Kind::BinaryExpression if c.op() == "==" => pair(c.left(), c.right()),
        Kind::IsPatternExpression if c.child(Field::Pattern).is_some_and(|p| p.text() == "null") => c.expr(),
        Kind::InvocationExpression if ctx.model.call(c).is_some_and(|m| m.is("System", "Object", "ReferenceEquals")) => {
            let mut args = c.args().filter_map(Node::expr);
            pair(args.next(), args.next())
        }
        _ => None,
    };
    let statement = if body.is(Kind::Block) { body.named().next().filter(|_| body.named().count() == 1) } else { Some(body) };
    let thrown = statement.filter(|s| s.is(Kind::ThrowStatement)).and_then(Node::expr);
    let (Some(subject), Some(thrown)) = (subject.filter(|s| s.is(Kind::Identifier)), thrown) else { return };
    let args: Vec<Node<'a>> = thrown.args().filter_map(Node::expr).collect();
    let named = matches!(args[..], [a] if ctx.model.constant(a).and_then(Const::as_str) == Some(subject.text()));
    let parameter = ctx.model.local(subject).is_some_and(|l| l.is_parameter() && l.ty.is_reference_type());
    if named && parameter && ctx.model.ty(thrown).is_named("System", "ArgumentNullException", 0) {
        let edits = vec![replace(node, format!("{}.ThrowIfNull({});", thrown.ty().map_or("ArgumentNullException", Node::text), subject.text()))];
        ctx.report_fix("UseThrowIfNullMethod", node.first_leaf(), "`ArgumentNullException.ThrowIfNull` does the same", Safety::Safe, edits);
    }
}

fn suppression<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.op() == "!" {
        ctx.report("NullableWarningSuppressionIsUsed", node.last_leaf(), "This hides a warning about a possible null");
    }
}

/// A hole of a message template: its byte range with braces, and its name.
struct Hole<'a> {
    range: std::ops::Range<usize>,
    name: &'a str,
}

/// The holes of a template and the braces without a partner.
fn parse_template(text: &str) -> (Vec<Hole<'_>>, Vec<usize>) {
    let bytes = text.as_bytes();
    let (mut holes, mut stray) = (Vec::new(), Vec::new());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b @ (b'{' | b'}') if bytes.get(i + 1) == Some(&b) => i += 1,
            b'{' => {
                let end = bytes[i + 1..].iter().position(|b| matches!(b, b'{' | b'}')).map(|p| i + 1 + p);
                match end.filter(|e| bytes[*e] == b'}') {
                    Some(e) => {
                        let name = text[i + 1..e].split([',', ':']).next().unwrap_or("");
                        holes.push(Hole { range: i..e + 1, name });
                        i = e;
                    }
                    None => stray.push(i),
                }
            }
            b'}' => stray.push(i),
            _ => {}
        }
        i += 1;
    }
    (holes, stray)
}

fn template_parameter<'a>(m: MemberRef<'a>) -> Option<usize> {
    let logging =
        m.container.is_named("Microsoft.Extensions.Logging", "LoggerExtensions") || m.container.is_named("Microsoft.Extensions.Logging", "LoggerMessage");
    if !logging {
        return None;
    }
    m.params.iter().position(|p| matches!(p.name, "message" | "messageFormat" | "formatString"))
}

fn message_template<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    let Some(at) = template_parameter(m) else { return };
    let args: Vec<Node<'a>> = node.args().collect();
    // The receiver of an extension call is not among the arguments.
    let extension = m.container.name == "LoggerExtensions"
        && node.expr().and_then(Node::expr).is_some_and(|r| !matches!(ctx.model.sym(r), cslint_lint::semantic::bind::Sym::Type(_)));
    let Some(index) = at.checked_sub(usize::from(extension)) else { return };
    let Some(literal) = args.get(index).and_then(|a| a.expr()).filter(|e| e.kind().is_string_literal()) else { return };
    // Positions in the text are positions in the file only without escapes.
    let source = literal.text();
    let Some(text) = source.strip_prefix('"').and_then(|s| s.strip_suffix('"')).filter(|s| !s.contains('\\') && !s.starts_with('"')) else { return };
    let start = literal.start() + 1;
    let values = &args[(index + 1).min(args.len())..];
    let (holes, stray) = parse_template(text);
    let broken = !stray.is_empty();
    for i in stray {
        let at = start + i as u32;
        let brace = ctx.file.slice(at..at + 1).to_string();
        let edits = vec![cslint_lint::Edit { range: at..at + 1, text: format!("{brace}{brace}") }];
        let message = "This brace has no partner; double it to write a brace";
        ctx.report_fix("StructuredMessageTemplateProblem", at..at + 1, message, Safety::Suggestion, edits);
    }
    let place = |h: &Hole| start + h.range.start as u32..start + h.range.end as u32;
    for (i, h) in holes.iter().enumerate() {
        let same = |o: &Hole| !h.name.is_empty() && o.name.eq_ignore_ascii_case(h.name);
        if !holes[..i].iter().any(same) && holes[i + 1..].iter().any(same) {
            ctx.report("DuplicateItemInLoggerTemplate", place(h), format!("`{}` appears more than once; later values replace earlier ones", h.name));
        }
    }
    let spread = values.len() == 1 && values[0].expr().is_some_and(|v| ctx.model.ty(v).element().is_some());
    if spread {
        return;
    }
    let given = if m.name.starts_with("Define") { m.type_params.len() } else { values.len() };
    for h in holes.iter().skip(given) {
        ctx.report("StructuredMessageTemplateProblem", place(h), format!("No value is passed for `{}`", h.name));
    }
    if !m.name.starts_with("Define") && !broken {
        for v in values.iter().skip(holes.len()) {
            ctx.report("StructuredMessageTemplateProblem", *v, "The template never shows this value");
        }
    }
}

fn binary<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(l), Some(r)) = (node.left(), node.right()) else { return };
    if matches!(node.op(), "<<" | ">>" | ">>>") {
        let zero = |n: Node<'a>| ctx.model.constant(n).and_then(Const::as_int).map(|v| v == 0);
        if zero(node) == Some(true) && zero(l) == Some(false) && zero(r) == Some(false) {
            let message = "This shifts every bit out; the result is always 0";
            ctx.report_fix("ShiftExpressionResultEqualsZero", node, message, Safety::Safe, vec![replace(node, "0")]);
        }
        return;
    }
    if !matches!(node.op(), "==" | "!=") {
        return;
    }
    let folded = |n: Node<'a>| {
        let n = n.unparen();
        let m = ctx.model.call(n).filter(|m| m.container.is_named("System", "String") && m.params.is_empty())?;
        let culture = match m.name {
            "ToLower" | "ToUpper" => "CurrentCultureIgnoreCase",
            "ToLowerInvariant" | "ToUpperInvariant" => "InvariantCultureIgnoreCase",
            _ => return None,
        };
        let receiver = n.expr().filter(|c| c.is(Kind::MemberAccessExpression)).and_then(Node::expr)?;
        Some((m.name, culture, receiver))
    };
    let (Some((a, comparison, x)), Some((b, _, y))) = (folded(l), folded(r)) else { return };
    let Some(op) = node.child(Field::Operator).filter(|_| a == b) else { return };
    let not = if node.op() == "!=" { "!" } else { "" };
    let text = format!("{not}string.Equals({}, {}, StringComparison.{comparison})", x.text(), y.text());
    ctx.report_fix(
        "SpecifyStringComparison",
        op,
        "Compare with a `StringComparison` instead of copying both texts",
        Safety::Suggestion,
        vec![replace(node, text)],
    );
}

fn static_lambda<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.has_modifier("static") {
        return;
    }
    let Some(argument) = node.outer_paren().parent().filter(|p| p.is(Kind::Argument)) else { return };
    let Some(call) = argument.parent().and_then(Node::parent) else { return };
    let Some(m) = ctx.model.call(call) else { return };
    let index = call.args().position(|a| a == argument).unwrap_or(0);
    let param = match argument.name() {
        Some(n) => m.params.iter().find(|p| p.name == n.text()),
        None => m.param_for(index),
    };
    let required = param.is_some_and(|p| p.attributes.iter().any(|a| a.ty.def().is_some_and(|d| d.name == "RequireStaticDelegateAttribute")));
    let Some(arrow) = node.find(Kind::FatArrow).filter(|_| required) else { return };
    let free = !cslint_rules_style::codestyle::captures(ctx, node) && ctx.project.info.lang_version.at_least(9);
    let edits = if free { vec![insert(node.start(), "static ")] } else { vec![] };
    ctx.report_fix("LambdaExpressionMustBeStatic", arrow, "This parameter asks for a `static` function, which allocates nothing", Safety::Safe, edits);
}

fn empty_contract<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(t), Some(name)) = (ctx.model.type_at(node), node.name()) else { return };
    let marked = |a: &cslint_lint::semantic::symbol::Attr<'a>, n: &str| a.ty.def().is_some_and(|d| d.namespace == "System.ServiceModel" && d.name == n);
    let contract = t.attributes().iter().any(|a| marked(a, "ServiceContractAttribute"));
    if contract && !t.members().all.iter().any(|m| m.attributes().iter().any(|a| marked(a, "OperationContractAttribute"))) {
        let message = format!("Clients see no operation of `{}`; add `[OperationContract]`", t.name);
        let edits = node
            .children()
            .chain(node.child(cslint_lint::syntax::Field::Body).into_iter().flat_map(Node::children))
            .find(|m| m.is(Kind::MethodDeclaration))
            .filter(|_| ctx.project.find_type("System.ServiceModel", "OperationContractAttribute", 0).is_some())
            .map(|m| cslint_rules_base::edits::with_attribute(ctx, m, "System.ServiceModel", "OperationContract"))
            .unwrap_or_default();
        ctx.report_fix("ServiceContractWithoutOperations", name, message, Safety::Suggestion, edits);
    }
}

fn unannotated_constructor<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(name)) = (ctx.model.member_at(node), node.name()) else { return };
    let annotated = |m: MemberRef<'a>| m.attributes().iter().any(|a| a.ty.def().is_some_and(|d| d.name == "MustDisposeResourceAttribute" && !d.is_source()));
    let initializer = node.find(Kind::ConstructorInitializer);
    let base = match initializer {
        Some(i) if i.text().trim_start_matches(':').trim_start().starts_with("base") => ctx.model.call(i),
        Some(_) => return,
        None => m.container.base().and_then(|b| ctx.project.constructors(b).into_iter().map(|f| f.member).find(|c| c.params.is_empty())),
    };
    if !m.is_static() && !annotated(m) && base.is_some_and(annotated) {
        let edits = if ctx.project.find_type("JetBrains.Annotations", "MustDisposeResourceAttribute", 0).is_some() {
            cslint_rules_base::edits::with_attribute(ctx, node, "JetBrains.Annotations", "MustDisposeResource")
        } else {
            vec![]
        };
        ctx.report_fix(
            "ConstructorWithMustDisposeResourceAttributeBaseIsNotAnnotated",
            name,
            "The base constructor is marked `[MustDisposeResource]`, which is not inherited",
            Safety::Suggestion,
            edits,
        );
    }
}
