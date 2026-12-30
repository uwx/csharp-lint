//! Expression simplifications and suspicious expressions.
use cslint_lint::semantic::symbol::{Const, Special};
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx, Safety, delete, replace};

pub const CHECKS: &[Check] = &[
    Check { ids: &["RedundantBoolCompare", "IDE0100"], kinds: &[Kind::BinaryExpression], run: bool_compare },
    Check { ids: &["DoubleNegationOperator"], kinds: &[Kind::PrefixUnaryExpression], run: double_negation },
    Check { ids: &["CS1717"], kinds: &[Kind::AssignmentExpression], run: self_assignment },
    Check { ids: &["CS1718", "EqualExpressionComparison"], kinds: &[Kind::BinaryExpression], run: self_comparison },
    Check { ids: &["CS0078"], kinds: &[Kind::IntegerLiteral], run: lowercase_l },
    Check { ids: &["ConvertToCompoundAssignment", "IDE0054"], kinds: &[Kind::AssignmentExpression], run: compound },
    Check {
        ids: &["RedundantEmptyObjectCreationArgumentList", "RedundantEmptyObjectOrCollectionInitializer"],
        kinds: &[Kind::ObjectCreationExpression],
        run: creation,
    },
    Check { ids: &["ConvertNullableToShortForm"], kinds: &[Kind::GenericName], run: nullable_form },
    Check { ids: &["CA1829", "UseCollectionCountProperty"], kinds: &[Kind::InvocationExpression], run: count_property },
    Check { ids: &["CA1825"], kinds: &[Kind::ArrayCreationExpression], run: empty_array },
    Check { ids: &["CA1507", "UseNameofExpression"], kinds: &[Kind::Argument], run: name_of },
];

/// Operand text, parenthesized when it binds looser than a unary operator.
fn negated<'a>(node: Node<'a>) -> String {
    let inner = node.unparen();
    let tight = inner.kind().is_literal()
        || matches!(
            inner.kind(),
            Kind::Identifier | Kind::MemberAccessExpression | Kind::InvocationExpression | Kind::ElementAccessExpression | Kind::PrefixUnaryExpression
        );
    if tight { format!("!{}", inner.text()) } else { format!("!({})", inner.text()) }
}

fn bool_compare<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(l), Some(r)) = (node.left(), node.right()) else { return };
    let equal = match node.op() {
        "==" => true,
        "!=" => false,
        _ => return,
    };
    let (literal, other) = if r.is(Kind::BooleanLiteral) { (r, l) } else { (l, r) };
    // `bool? == true` is meaningful.
    if !literal.is(Kind::BooleanLiteral) || !ctx.model.ty(other).is_bool() || ctx.model.member(node).is_some() {
        return;
    }
    let keep = equal == (literal.text() == "true");
    let text = if keep { other.text().to_string() } else { negated(other) };
    let message = format!("Comparing with `{}` is redundant", literal.text());
    for id in ["RedundantBoolCompare", "IDE0100"] {
        let at = match id {
            "RedundantBoolCompare" if literal == r => l.end()..r.end(),
            "RedundantBoolCompare" => l.start()..r.start(),
            _ => node.range(),
        };
        let at = trimmed(ctx.file.slice(at.clone()), at.start);
        ctx.report_fix(id, at, message.clone(), Safety::Safe, vec![replace(node, text.clone())]);
    }
}

fn double_negation<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(inner) = node.expr().map(Node::unparen) else { return };
    if node.op() != "!" || !inner.is(Kind::PrefixUnaryExpression) || inner.op() != "!" || ctx.model.member(inner).is_some() {
        return;
    }
    if let Some(e) = inner.expr() {
        ctx.report_fix("DoubleNegationOperator", node, "Two negations cancel each other out", Safety::Safe, vec![replace(node, e.text())]);
    }
}

/// Plain variable or field path that yields the same storage on every evaluation.
fn is_stable_path<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> bool {
    match node.kind() {
        Kind::This | Kind::Base => true,
        Kind::Identifier => ctx.model.local(node).is_some() || ctx.model.member(node).is_some_and(|m| m.is_field() || m.is_property()),
        Kind::MemberAccessExpression => {
            node.expr().is_some_and(|e| is_stable_path(ctx, e) || ctx.model.is_type_name(e)) && node.name().is_some_and(|n| is_stable_path(ctx, n))
        }
        _ => false,
    }
}

/// `x` and `this.x` name the same thing.
fn without_this<'a>(node: Node<'a>) -> Node<'a> {
    match node.expr() {
        Some(e) if node.is(Kind::MemberAccessExpression) && e.is(Kind::This) => node.name().unwrap_or(node),
        _ => node,
    }
}

fn self_assignment<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(l), Some(r)) = (node.left(), node.right()) else { return };
    if node.op() != "=" || node.parent_kind() == Kind::InitializerExpression || !is_stable_path(ctx, l) {
        return;
    }
    let same = without_this(l).same_code(without_this(r)) && ctx.model.sym(l) == ctx.model.sym(r);
    // The compiler only looks at variables; property setters may have effects.
    let variable = ctx.model.local(l).is_some() || ctx.model.member(l).is_some_and(|m| m.is_field());
    if same && variable {
        let edits = match node.parent().filter(|p| p.is(Kind::ExpressionStatement)) {
            Some(s) if s.parent_kind() == Kind::Block => vec![delete(cslint_rules_base::statements::whole_lines(s))],
            _ => vec![],
        };
        ctx.report_fix("CS1717", node, format!("`{}` is assigned to itself", l.text()), Safety::Suggestion, edits);
    }
}

fn self_comparison<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(l), Some(r)) = (node.left(), node.right()) else { return };
    if !matches!(node.op(), "==" | "!=" | "<" | ">" | "<=" | ">=") || !is_stable_path(ctx, l) || !without_this(l).same_code(without_this(r)) {
        return;
    }
    // `x != x` is the NaN test.
    if ctx.model.ty(l).strip_nullable().is_floating() {
        return;
    }
    let ty = ctx.model.ty(l).strip_nullable();
    let builtin = ty.special().keyword().is_some() || ty.is_enum() || ty.is(Special::String) || ty.is(Special::Object);
    let value = if node.op() == "==" { "true" } else { "false" };
    let edits = if builtin { vec![replace(node, value)] } else { vec![] };
    let message = format!("Both sides of `{}` are the same expression", node.op());
    ctx.report_fix("EqualExpressionComparison", node, message.clone(), Safety::Safe, edits.clone());
    if ctx.model.local(l).is_some() || ctx.model.member(l).is_some_and(|m| m.is_field()) {
        ctx.report_fix("CS1718", node, message, Safety::Safe, edits);
    }
}

fn lowercase_l<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let text = node.text();
    if text.ends_with('l') && !text.ends_with("ul") && !text.ends_with("Ul") {
        let fixed = format!("{}L", &text[..text.len() - 1]);
        ctx.report_fix("CS0078", node, "Write the long suffix as `L`; `l` looks like the digit 1", Safety::Safe, vec![replace(node, fixed)]);
    }
}

/// The part of `text`, which starts at `start`, without surrounding whitespace.
fn trimmed(text: &str, start: u32) -> std::ops::Range<u32> {
    let from = start + (text.len() - text.trim_start().len()) as u32;
    from..from + text.trim().len() as u32
}

fn compound<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(l), Some(r)) = (node.left(), node.right()) else { return };
    let op = r.op();
    if node.op() != "=" || !r.is(Kind::BinaryExpression) || !matches!(op, "+" | "-" | "*" | "/" | "%" | "&" | "|" | "^" | "<<" | ">>" | ">>>") {
        return;
    }
    if node.parent_kind() == Kind::InitializerExpression || !is_stable_path(ctx, l) {
        return;
    }
    let (Some(a), Some(b)) = (r.left(), r.right()) else { return };
    if !a.same_code(l) {
        return;
    }
    let text = format!("{} {op}= {}", l.text(), b.unparen().text());
    for id in ["ConvertToCompoundAssignment", "IDE0054"] {
        // ReSharper marks the repeated operand.
        let at = if id == "IDE0054" { node } else { a };
        ctx.report_fix(id, at, format!("Use `{op}=`"), Safety::Safe, vec![replace(node, text.clone())]);
    }
}

fn creation<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let args = node.child(Field::Arguments);
    let Some(init) = node.child(Field::Initializer) else { return };
    if init.named().next().is_none() {
        let edits = match args {
            Some(a) => vec![delete(a.end()..init.end())],
            None => vec![cslint_lint::Edit { range: node.ty().map_or(init.start(), Node::end)..init.end(), text: "()".into() }],
        };
        ctx.report_fix("RedundantEmptyObjectOrCollectionInitializer", init, "The initializer is empty", Safety::Safe, edits);
    } else if let Some(a) = args.filter(|a| a.named().next().is_none()) {
        ctx.report_fix(
            "RedundantEmptyObjectCreationArgumentList",
            a,
            "An empty argument list is not needed before an initializer",
            Safety::Safe,
            // `new { … }` would be something else, so the type has to stay.
            std::iter::once(delete(a.range())).chain(node.ty().map(|t| replace(t, t.text()))).collect(),
        );
    }
}

fn nullable_form<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let qualified = node.parent().filter(|p| p.is(Kind::QualifiedName));
    let whole = qualified.unwrap_or(node);
    // `nameof`, `typeof(Nullable<>)`, crefs and static access keep the long form.
    if matches!(whole.parent_kind(), Kind::UsingDirective | Kind::MemberAccessExpression | Kind::Argument) {
        return;
    }
    if let Some(inner) = ctx.model.ty(node).nullable_underlying().filter(|_| node.name().is_some_and(|n| n.text() == "Nullable")) {
        let Some(arg) = node.find(Kind::TypeArgumentList).and_then(Node::first_named) else { return };
        if !inner.is_error() {
            ctx.report_fix(
                "ConvertNullableToShortForm",
                whole,
                format!("Use `{}?`", arg.text()),
                Safety::Safe,
                vec![replace(whole, format!("{}?", arg.text()))],
            );
        }
    }
}

fn count_property<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(callee) = node.expr().filter(|c| c.is(Kind::MemberAccessExpression)) else { return };
    let (Some(receiver), Some(name)) = (callee.expr(), callee.name()) else { return };
    let is_count = ctx.model.call(node).is_some_and(|m| m.is("System.Linq", "Enumerable", "Count") && m.params.len() == 1);
    if !is_count || node.args().next().is_some() {
        return;
    }
    let ty = ctx.model.ty(receiver);
    let property = if ty.element().is_some() {
        "Length"
    } else {
        let has = |n: &str| ctx.project.lookup(ty, n).first().is_some_and(|f| f.member.is_property() && f.ty().is(Special::Int32));
        match (has("Count"), has("Length")) {
            (true, _) => "Count",
            (_, true) => "Length",
            _ => return,
        }
    };
    for id in ["CA1829", "UseCollectionCountProperty"] {
        ctx.report_fix(
            id,
            if id == "CA1829" { node } else { node.child(Field::Arguments).unwrap_or(node) },
            format!("Read `{property}` instead of enumerating with `Count()`"),
            Safety::Safe,
            if cslint_rules_base::netquality::is_discarded(ctx, node) {
                vec![]
            } else {
                vec![cslint_lint::Edit { range: name.start()..node.end(), text: property.into() }]
            },
        );
    }
}

fn empty_array<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(ty) = node.ty() else { return };
    let ranks: Vec<Node<'a>> = ty.find_all(Kind::ArrayRankSpecifier).collect();
    let [rank] = ranks[..] else { return };
    let empty = match rank.first_named() {
        Some(size) => ctx.model.constant(size) == Some(&Const::Int(0)),
        None => node.child(Field::Initializer).is_some_and(|i| i.named().next().is_none()),
    };
    // Attribute arguments must be constants.
    if !empty || rank.has(Kind::Comma) || node.ancestor(Kind::Attribute).is_some() || !ctx.project.has_type("System.Array") {
        return;
    }
    if let Some(element) = ty.ty() {
        ctx.report_fix("CA1825", node, "Reuse the shared empty array", Safety::Safe, vec![replace(node, format!("Array.Empty<{}>()", element.text()))]);
    }
}

fn name_of<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(e) = node.expr().filter(|e| e.is(Kind::StringLiteral)) else { return };
    let Some(Const::Str(value)) = ctx.model.constant(e) else { return };
    let Some(call) = node.parent().and_then(Node::parent) else { return };
    let Some(callee) = ctx.model.call(call) else { return };
    let index = call.args().position(|a| a == node).unwrap_or(0);
    let param = match node.name() {
        Some(n) => callee.params.iter().find(|p| p.name == n.text()),
        None => callee.param_for(index),
    };
    if cslint_lint::unity::takes_name(callee) {
        // `StartCoroutine("Run")`
        let own =
            ctx.model.enclosing_type(node).is_some_and(|t| t.members().named(value).iter().any(|m| m.is_method() && cslint_lint::unity::can_start(callee, m)));
        if own {
            let edits = vec![replace(e, format!("nameof({value})"))];
            ctx.report_fix("UseNameofExpression", e, format!("Use `nameof({value})` so renames stay in sync"), Safety::Safe, edits);
        }
        return;
    }
    if !param.is_some_and(|p| p.name == "paramName") {
        return;
    }
    let in_scope = ctx.model.locals().any(|l| l.is_parameter() && l.name == value && l.function().is_some_and(|f| f.contains(node)));
    if in_scope {
        for id in ["CA1507", "UseNameofExpression"] {
            ctx.report_fix(id, e, format!("Use `nameof({value})` so renames stay in sync"), Safety::Safe, vec![replace(e, format!("nameof({value})"))]);
        }
    }
}
