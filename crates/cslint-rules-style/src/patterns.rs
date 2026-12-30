//! Conditions that read better as patterns.
use super::codestyle::null_test;
use super::structure::never_completes;
use cslint_lint::Edit;
use cslint_lint::semantic::bind::Sym;
use cslint_lint::semantic::symbol::Special;
use cslint_lint::semantic::ty::{Ann, Ty};
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::usage::{Access as Use, access_of};
use cslint_lint::{Check, Ctx, Safety, delete, replace};
use cslint_rules_base::edits::{claim, value_name};
use cslint_rules_base::statements::whole_lines;

pub const CHECKS: &[Check] = &[
    Check {
        ids: &["MergeIntoPattern", "MergeSequentialChecks", "MergeIntoNegatedPattern", "ReplaceWithStringIsNullOrEmpty"],
        kinds: &[Kind::BinaryExpression],
        run: joined_tests,
    },
    Check {
        ids: &["ConvertTypeCheckToNullCheck", "ConvertTypeCheckPatternToNullCheck", "MergeCastWithTypeCheck", "ArrangeNullCheckingPattern"],
        kinds: &[Kind::IsExpression, Kind::IsPatternExpression],
        run: type_test,
    },
    Check { ids: &["UsePatternMatching", "UseNegatedPatternMatching"], kinds: &[Kind::AsExpression], run: as_then_test },
    Check { ids: &["ConvertIfStatementToSwitchStatement"], kinds: &[Kind::IfStatement], run: if_to_switch },
    Check { ids: &["RedundantEmptySwitchSection"], kinds: &[Kind::SwitchSection], run: empty_section },
];

/// `a.B.C` made of locals, fields and properties, so that reading it twice gives the same value.
fn is_path<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> bool {
    let node = node.unparen();
    match node.kind() {
        Kind::This => true,
        Kind::Identifier => match ctx.model.sym(node) {
            Sym::Local(_) => true,
            Sym::Member(m) => m.is_field() || m.is_property(),
            _ => false,
        },
        Kind::MemberAccessExpression => {
            let value = ctx.model.member(node).is_some_and(|m| (m.is_field() || m.is_property()) && !m.is_const());
            value && node.expr().is_some_and(|e| is_path(ctx, e) || ctx.model.is_type_name(e))
        }
        _ => false,
    }
}

/// One operand of `&&` or `||`.
#[derive(Clone, Copy)]
enum Test<'a> {
    /// The subject is known to be non-null when this holds.
    NotNull(Node<'a>),
    IsNull(Node<'a>),
    /// `x > 1`, `1 <= x`, `x != 1`.
    Range(Node<'a>),
    /// Anything else a property pattern can express about the path.
    Value(Node<'a>, bool),
}

impl<'a> Test<'a> {
    fn path(self) -> Node<'a> {
        match self {
            Test::NotNull(n) | Test::IsNull(n) | Test::Range(n) | Test::Value(n, _) => n,
        }
    }
}

fn read<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> Option<Test<'a>> {
    let node = node.unparen();
    let nullable_value = |n: Node<'a>| n.is(Kind::MemberAccessExpression) && n.name().is_some_and(|m| m.text() == "HasValue");
    if let Some((subject, is_null)) = null_test(ctx, node).filter(|(s, _)| is_path(ctx, *s)) {
        return Some(if is_null { Test::IsNull(subject) } else { Test::NotNull(subject) });
    }
    match node.kind() {
        Kind::MemberAccessExpression if nullable_value(node) => node.expr().filter(|e| is_path(ctx, *e)).map(Test::NotNull),
        Kind::Identifier | Kind::MemberAccessExpression => is_path(ctx, node).then_some(Test::Value(node, true)),
        Kind::PrefixUnaryExpression if node.op() == "!" => {
            node.expr().map(Node::unparen).filter(|e| is_path(ctx, *e) && !nullable_value(*e)).map(|e| Test::Value(e, false))
        }
        Kind::BinaryExpression => {
            let (l, r) = (node.left()?.unparen(), node.right()?.unparen());
            let (subject, value) = if ctx.model.constant(r).is_some() { (l, r) } else { (r, l) };
            if ctx.model.constant(value).is_none() || !is_path(ctx, subject) {
                return None;
            }
            match node.op() {
                "<" | ">" | "<=" | ">=" => Some(Test::Range(subject)),
                "==" => Some(Test::Value(subject, true)),
                "!=" => Some(Test::Value(subject, false)),
                _ => None,
            }
        }
        Kind::IsPatternExpression => {
            let subject = node.expr()?.unparen();
            let mut pattern = node.child(Field::Pattern)?;
            while pattern.is(Kind::ParenthesizedPattern) {
                pattern = pattern.first_named()?;
            }
            match pattern.kind() {
                Kind::RecursivePattern | Kind::DeclarationPattern | Kind::ListPattern => is_path(ctx, subject).then_some(Test::NotNull(subject)),
                Kind::NegatedPattern => is_path(ctx, subject).then_some(Test::Value(subject, false)),
                _ => is_path(ctx, subject).then_some(Test::Value(subject, true)),
            }
        }
        _ => None,
    }
}

/// `path` with one or more members taken from `subject`.
fn starts_with<'a>(path: Node<'a>, subject: Node<'a>) -> bool {
    let mut at = path;
    while let Some(e) = at.expr().filter(|_| at.is(Kind::MemberAccessExpression)) {
        if e.unparen().same_code(subject) {
            return true;
        }
        at = e;
    }
    false
}

fn is_never_null<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> bool {
    let ty = ctx.model.ty(node);
    let certain = |t: Ty<'a>| t.is_known() && t.nullable_underlying().is_none() && (t.is_value_type() || t.ann == Ann::NotNull);
    // `var` is always declared nullable; what it was given decides.
    let given = ctx.model.local(node).and_then(|l| l.decl.child(Field::Value)).is_some_and(|v| certain(ctx.model.ty(v)));
    certain(ty) || given
}

/// The variable a pattern declares and the operand that uses it: `x is string s && s.Length > 0`.
fn declared_in<'a>(node: Node<'a>) -> Option<Node<'a>> {
    let pattern = node.unparen().child(Field::Pattern)?;
    pattern.child(Field::Designation).or_else(|| pattern.name()).filter(|n| n.is(Kind::Identifier))
}

/// Whether two neighboring operands of `&&` fit one pattern, and whether that rests on a null check.
fn merges<'a>(ctx: &Ctx<'a, '_>, left: Node<'a>, right: Node<'a>) -> Option<bool> {
    if let (Some(name), Some(t)) = (declared_in(left), read(ctx, right)) {
        let var = left.unparen().child(Field::Pattern).is_some_and(|p| p.is(Kind::VarPattern));
        let mut root = t.path();
        while let Some(e) = root.expr() {
            root = e.unparen();
        }
        if root.text() == name.text() && if var { matches!(t, Test::Range(_)) } else { root != t.path() } {
            return Some(true);
        }
    }
    // `is not null` is left alone.
    let bare = left.unparen();
    if bare.is(Kind::IsPatternExpression) && bare.child(Field::Pattern).is_some_and(|p| p.is(Kind::NegatedPattern)) {
        return None;
    }
    let differs = |n: Node<'a>| n.unparen().is(Kind::BinaryExpression) && n.unparen().op() == "!=";
    let (a, b) = (read(ctx, left)?, read(ctx, right)?);
    // On the right, a null test of another property is as good as any.
    let b = match b {
        Test::IsNull(n) | Test::NotNull(n) if !matches!(a, Test::NotNull(_)) => Test::Value(n, true),
        b => b,
    };
    match (a, b) {
        (Test::NotNull(s), _) if starts_with(b.path(), s) => Some(true),
        (Test::Range(x), Test::Range(y) | Test::Value(y, false)) if x.same_code(y) => Some(false),
        (Test::Value(..) | Test::Range(_), Test::Value(..) | Test::Range(_)) if !differs(left) && !differs(right) => {
            let owners = a.path().expr().zip(b.path().expr());
            let shared = owners.filter(|(x, y)| x.same_code(*y) && !x.is(Kind::This) && !ctx.model.is_type_name(*x));
            shared.filter(|(x, _)| !a.path().same_code(b.path()) && is_never_null(ctx, *x)).map(|_| false)
        }
        _ => None,
    }
}

fn last_operand<'a>(node: Node<'a>, op: &str) -> Node<'a> {
    let mut at = node.unparen();
    while let Some(r) = at.right().filter(|_| at.is(Kind::BinaryExpression) && at.op() == op) {
        at = r.unparen();
    }
    at
}

/// Whether only the operator stands between two operands.
fn adjacent<'a>(ctx: &Ctx<'a, '_>, left: Node<'a>, right: Node<'a>, op: &str) -> bool {
    ctx.file.slice(left.end()..right.start()).trim() == op
}

/// The tested value when `==` on it means what a pattern means.
fn plain_subject<'a>(ctx: &Ctx<'a, '_>, test: Option<Test<'a>>) -> Option<Node<'a>> {
    let (Test::NotNull(subject) | Test::IsNull(subject)) = test? else { return None };
    let ty = ctx.model.ty(subject);
    let overloaded = !ty.is_string() && !ctx.project.lookup(ty, "op_Equality").is_empty();
    (ty.is_known() && !ty.has_error() && ty.nullable_underlying().is_none() && !ty.is_value_type() && !overloaded).then_some(subject)
}

/// `a?.B != null` for `a != null && a.B != null`.
fn conditional_access<'a>(ctx: &Ctx<'a, '_>, left: Node<'a>, right: Node<'a>, op: &str) -> Vec<Edit> {
    let (Some(subject), Some(second)) = (plain_subject(ctx, read(ctx, left)), read(ctx, right)) else { return vec![] };
    if !matches!(second, Test::NotNull(_) | Test::IsNull(_))
        || !left.is(Kind::BinaryExpression)
        || !adjacent(ctx, left, right, op)
        || ctx.in_expression_tree(right)
    {
        return vec![];
    }
    let mut at = second.path();
    while let Some(e) = at.expr() {
        if e.same_code(subject) {
            return vec![delete(left.start()..right.start()), cslint_lint::insert(e.end(), "?")];
        }
        at = e;
    }
    vec![]
}

/// `a is { B: 1 }` for `a != null && a.B == 1`, and its negation.
fn property_pattern<'a>(ctx: &Ctx<'a, '_>, left: Node<'a>, right: Node<'a>, op: &str) -> Vec<Edit> {
    let Some(subject) = plain_subject(ctx, read(ctx, left)).filter(|_| left.is(Kind::BinaryExpression) && adjacent(ctx, left, right, op)) else {
        return vec![];
    };
    let Some(path) = read(ctx, right).map(Test::path) else { return vec![] };
    let (mut names, mut at) = (Vec::new(), path);
    while !at.same_code(subject) {
        let (Some(e), Some(n)) = (at.expr(), at.name()) else { return vec![] };
        // `Value` and `HasValue` of a nullable have no place in a pattern.
        if !at.is(Kind::MemberAccessExpression) || ctx.model.ty(e).nullable_underlying().is_some() {
            return vec![];
        }
        names.push(n.text());
        at = e;
    }
    names.reverse();
    if names.is_empty() || names.len() > 1 && !ctx.project.info.lang_version.at_least(10) {
        return vec![];
    }
    let Some(value) = path_pattern(ctx, right.unparen(), path, op == "||") else { return vec![] };
    let not = if op == "||" { "not " } else { "" };
    vec![Edit { range: left.start()..right.end(), text: format!("{} is {not}{{ {}: {value} }}", subject.text(), names.join(".")) }]
}

/// What a test demands of a path, as a pattern.
fn path_pattern<'a>(ctx: &Ctx<'a, '_>, test: Node<'a>, path: Node<'a>, negated: bool) -> Option<String> {
    let ty = ctx.model.ty(path);
    match test.kind() {
        Kind::Identifier | Kind::MemberAccessExpression => (test == path && !negated && ty.is_bool()).then(|| "true".to_string()),
        Kind::PrefixUnaryExpression => ty.is_bool().then(|| if negated { "true".into() } else { "false".into() }),
        Kind::BinaryExpression => {
            let (l, r) = (test.left()?, test.right()?);
            let swapped = !l.unparen().same_code(path);
            let value = if swapped { l } else { r };
            let (own, given) = (ty.nullable_underlying().unwrap_or(ty), ctx.model.ty(value));
            let null = value.is(Kind::NullLiteral);
            let number = own.is_integral() && !own.is(cslint_lint::semantic::symbol::Special::Char) && value.is(Kind::IntegerLiteral);
            if own.is_floating() || !null && !number && !own.same(given) || value.is_any(&[Kind::ConditionalExpression, Kind::BinaryExpression]) {
                return None;
            }
            let op = match (test.op(), negated) {
                ("==", false) | ("!=", true) => "",
                ("!=", false) => "not ",
                (o @ ("<" | "<=" | ">" | ">="), false) => match (o, swapped) {
                    ("<", true) => "> ",
                    ("<=", true) => ">= ",
                    (">", true) => "< ",
                    (">=", true) => "<= ",
                    ("<", _) => "< ",
                    ("<=", _) => "<= ",
                    (">", _) => "> ",
                    _ => ">= ",
                },
                _ => return None,
            };
            Some(format!("{op}{}", value.text()))
        }
        _ => None,
    }
}

/// `x is T t` with `t` in place of the casts that follow.
fn declared_cast<'a>(ctx: &Ctx<'a, '_>, test: Node<'a>, subject: Node<'a>, target: Node<'a>, to: Ty<'a>) -> Vec<Edit> {
    let top = test.ancestors().find(|a| a.kind().is_statement() || a.kind().is_member_declaration()).unwrap_or(test);
    // Only where the test has succeeded is the variable set.
    let mut regions = Vec::new();
    let mut at = test.outer_paren();
    while let Some(p) = at.parent() {
        if p.is(Kind::BinaryExpression) && p.op() == "&&" {
            regions.extend(p.right().filter(|_| at.field() == Field::Left));
            at = p.outer_paren();
        } else {
            let branch = p.is_any(&[Kind::IfStatement, Kind::ConditionalExpression]) && at.field() == Field::Condition;
            regions.extend(p.child(Field::Consequence).filter(|_| branch));
            break;
        }
    }
    let changed = top.walk().any(|n| n.same_code(subject) && access_of(n) != Use::Read);
    if changed || !to.is_reference_type() || ctx.model.local(subject).is_none() || ctx.in_expression_tree(test) || !test.is(Kind::IsExpression) {
        return vec![];
    }
    let name = value_name(ctx, target);
    let mut edits = vec![cslint_lint::insert(target.end(), format!(" {name}")), claim(test)];
    for n in regions.iter().flat_map(|r| r.walk()).filter(|n| n.is_any(&[Kind::CastExpression, Kind::AsExpression])) {
        let same = n.expr().or_else(|| n.left()).is_some_and(|e| e.unparen().same_code(subject));
        if same && n.ty().or_else(|| n.right()).is_some_and(|t| ctx.model.ty(t).same(to)) {
            edits.push(replace(n.outer_paren(), name.as_str()));
        }
    }
    edits
}

fn joined_tests<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(l), Some(r), Some(op)) = (node.left(), node.right(), node.operator()) else { return };
    let patterns = ctx.project.info.lang_version.at_least(9) && !ctx.in_expression_tree(node);
    match node.op() {
        "&&" => {
            empty_string(ctx, node, l, r, false);
            let left = last_operand(l, "&&");
            if let Some(null_check) = merges(ctx, left, r).filter(|_| patterns) {
                // Report a run of tests on the same value once.
                let inner = l.unparen();
                let earlier = inner.is(Kind::BinaryExpression) && inner.op() == "&&" && {
                    let first = inner.left().map(|x| last_operand(x, "&&"));
                    first.zip(inner.right()).is_some_and(|(x, y)| merges(ctx, x, y).is_some())
                };
                if null_check || !earlier {
                    let edits = property_pattern(ctx, left, r, "&&");
                    ctx.report_fix("MergeIntoPattern", op, "Both tests fit one pattern", Safety::Safe, edits);
                }
            }
            let checks = (read(ctx, left), read(ctx, r));
            let sequential = match checks {
                (Some(Test::NotNull(a)), Some(Test::NotNull(b))) => starts_with(b, a),
                (Some(Test::NotNull(a)), Some(Test::Range(b) | Test::Value(b, true))) => {
                    ctx.model.ty(a).nullable_underlying().is_some() && starts_with(b, a) && b.name().is_some_and(|n| n.text() == "Value")
                }
                _ => false,
            };
            if sequential {
                let edits = conditional_access(ctx, left, r, node.op());
                ctx.report_fix("MergeSequentialChecks", op, "The second test implies the first with `?.`", Safety::Safe, edits);
            }
        }
        "||" => {
            empty_string(ctx, node, l, r, true);
            let left = last_operand(l, "||");
            let second = read(ctx, r);
            if let (Some(Test::IsNull(a)), Some(Test::IsNull(b))) = (read(ctx, left), second) {
                if starts_with(b, a) {
                    let edits = conditional_access(ctx, left, r, node.op());
                    ctx.report_fix("MergeSequentialChecks", op, "The second test implies the first with `?.`", Safety::Safe, edits);
                }
            }
            if let Some(t @ Test::Value(path, false)) = second {
                let compared = left.is(Kind::BinaryExpression) && matches!(read(ctx, left), Some(Test::IsNull(s)) if starts_with(path, s));
                // `x is not { } y || y.Z != 1`
                let mut root = t.path();
                while let Some(e) = root.expr() {
                    root = e.unparen();
                }
                let negated = left.child(Field::Pattern).filter(|p| p.is(Kind::NegatedPattern)).and_then(Node::first_named);
                let declared = negated.and_then(|p| p.child(Field::Designation).or_else(|| p.name())).is_some_and(|n| n.text() == root.text() && root != path);
                if patterns && (compared || declared) {
                    let edits = property_pattern(ctx, left, r, "||");
                    ctx.report_fix("MergeIntoNegatedPattern", op, "Both tests fit one negated pattern", Safety::Safe, edits);
                }
            }
        }
        _ => {}
    }
}

/// `s == null || s.Length == 0` and its negation.
fn empty_string<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>, l: Node<'a>, r: Node<'a>, empty: bool) {
    let (Some((subject, is_null)), r) = (null_test(ctx, l), r.unparen()) else { return };
    if is_null != empty || !ctx.model.ty(subject).is_string() || !r.is(Kind::BinaryExpression) || ctx.in_expression_tree(node) {
        return;
    }
    let (Some(a), Some(b)) = (r.left(), r.right()) else { return };
    let length = a.is(Kind::MemberAccessExpression) && a.name().is_some_and(|n| n.text() == "Length") && a.expr().is_some_and(|e| e.same_code(subject));
    let zero = length && b.text() == "0" && if empty { r.op() == "==" } else { matches!(r.op(), "!=" | ">") };
    let blank = a.same_code(subject) && matches!(b.text(), "\"\"" | "string.Empty") && r.op() == if empty { "==" } else { "!=" };
    if zero || blank {
        let text = format!("{}string.IsNullOrEmpty({})", if empty { "" } else { "!" }, subject.text());
        ctx.report_fix("ReplaceWithStringIsNullOrEmpty", node, "Use `string.IsNullOrEmpty`", Safety::Safe, vec![replace(node, text)]);
    }
}

fn type_test<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(subject) = node.expr().or_else(|| node.left()) else { return };
    let Some(keyword) = node.find(Kind::KwIs) else { return };
    let pattern = node.child(Field::Pattern);
    let blank = pattern.filter(|p| p.is(Kind::RecursivePattern) && p.leaves().map(Node::text).collect::<String>() == "{}");
    if let Some(p) = blank {
        ctx.report_fix("ArrangeNullCheckingPattern", p, "Say `not null`", Safety::Safe, vec![replace(p, "not null")]);
        return;
    }
    let declares = pattern.is_some_and(|p| p.is(Kind::DeclarationPattern));
    let Some(target) = (match pattern {
        None => node.ty().or_else(|| node.right()),
        Some(p) if declares => p.ty(),
        _ => None,
    }) else {
        return;
    };
    let (from, to) = (ctx.model.ty(subject), ctx.model.ty(target));
    if from.has_error() || to.has_error() || !to.is_known() {
        return;
    }
    let unwraps = declares && from.nullable_underlying().is_some_and(|u| u.same(to));
    if unwraps || from.is_reference_type() && !from.is_dynamic() && ctx.project.implicit_reference(from, to) {
        let id = if declares { "ConvertTypeCheckPatternToNullCheck" } else { "ConvertTypeCheckToNullCheck" };
        let patterns = ctx.project.info.lang_version.at_least(9) && !ctx.in_expression_tree(node);
        let edits = if declares {
            vec![replace(target, "{ }")]
        } else if patterns {
            vec![replace(target, "not null")]
        } else {
            vec![]
        };
        ctx.report_fix(id, keyword.start()..target.end(), "Only `null` fails this test", Safety::Safe, edits);
    }
    if declares || !is_path(ctx, subject) {
        return;
    }
    // A cast to the tested type that runs only when the test succeeded.
    let casts = |scope: Node<'a>| {
        scope.walk().any(|n| {
            n.is_any(&[Kind::CastExpression, Kind::AsExpression])
                && n.expr().or_else(|| n.left()).is_some_and(|e| e.unparen().same_code(subject))
                && n.ty().or_else(|| n.right()).is_some_and(|t| ctx.model.ty(t).same(to))
        })
    };
    let mut at = node.outer_paren();
    let merged = loop {
        let Some(p) = at.parent() else { break false };
        if p.is(Kind::BinaryExpression) && p.op() == "&&" {
            if at.field() == Field::Left && p.right().is_some_and(casts) {
                break true;
            }
            at = p.outer_paren();
        } else {
            let branch = p.is_any(&[Kind::IfStatement, Kind::ConditionalExpression]) && at.field() == Field::Condition;
            break branch && p.child(Field::Consequence).is_some_and(casts);
        }
    };
    if merged {
        let edits = declared_cast(ctx, node, subject, target, to);
        ctx.report_fix("MergeCastWithTypeCheck", keyword, "The pattern can declare the converted value", Safety::Safe, edits);
    }
}

/// `if (o is T s)` for `var s = o as T; if (s != null)`.
pub fn with_pattern<'a>(ctx: &Ctx<'a, '_>, statement: Node<'a>, next: Node<'a>, value: Node<'a>, ty: Node<'a>, name: &str, negated: bool) -> Vec<Edit> {
    let mut first = next.condition();
    while let Some(c) = first.map(Node::unparen).filter(|c| c.is(Kind::BinaryExpression) && matches!(c.op(), "&&" | "||")) {
        first = c.left();
    }
    let Some(test) = first.filter(|_| !negated || ctx.project.info.lang_version.at_least(9)) else { return vec![] };
    let not = if negated { "not " } else { "" };
    let target = ty.text().trim_end_matches('?');
    vec![delete(whole_lines(statement)), replace(test, format!("{} is {not}{target} {name}", value.text()))]
}

fn as_then_test<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(value), Some(ty), Some(declarator)) = (node.expr().or_else(|| node.left()), node.ty().or_else(|| node.right()), node.parent()) else { return };
    let Some(statement) =
        declarator.parent().and_then(Node::parent).filter(|s| declarator.is(Kind::VariableDeclarator) && s.is(Kind::LocalDeclarationStatement))
    else {
        return;
    };
    let (Some(local), Some(next)) = (ctx.model.declared(declarator), statement.next_named().filter(|n| n.is(Kind::IfStatement))) else { return };
    let mut operands = Vec::new();
    let mut condition = next.condition().map(Node::unparen);
    while let Some(c) = condition.filter(|c| c.is(Kind::BinaryExpression) && matches!(c.op(), "&&" | "||")) {
        operands.push(c.op());
        condition = c.left().map(Node::unparen);
    }
    let Some((_, is_null)) = condition.and_then(|c| null_test(ctx, c)).filter(|(e, _)| ctx.model.local(*e) == Some(local)) else { return };
    let outside = |scope: &[Node<'a>]| {
        ctx.model.nodes().any(|(n, i)| i.sym == Sym::Local(local) && n.is(Kind::Identifier) && n.start() > next.start() && !scope.iter().any(|s| s.contains(n)))
    };
    let (Some(test), Some(then)) = (next.condition(), next.child(Field::Consequence)) else { return };
    let keyword = node.find(Kind::KwAs).map_or(value.end(), Node::start);
    if !is_null && operands.iter().all(|o| *o == "&&") && !outside(&[test, then]) {
        ctx.report_fix(
            "UsePatternMatching",
            keyword..ty.end(),
            "Convert and test with a pattern",
            Safety::Safe,
            with_pattern(ctx, statement, next, value, ty, local.name, false),
        );
    } else if is_null && operands.iter().all(|o| *o == "||") && next.child(Field::Alternative).is_none() && never_completes(then) {
        ctx.report_fix(
            "UseNegatedPatternMatching",
            keyword..ty.end(),
            "Convert and test with a negated pattern",
            Safety::Safe,
            with_pattern(ctx, statement, next, value, ty, local.name, true),
        );
    }
}

/// What the first operand of a condition tests; the other operands would move to `when` clauses.
fn governing<'a>(ctx: &Ctx<'a, '_>, condition: Node<'a>) -> Option<String> {
    let c = condition.unparen();
    let text = |n: Node<'a>| n.leaves().map(Node::text).collect::<String>();
    if c.is(Kind::BinaryExpression) && matches!(c.op(), "&&" | "||") {
        let (l, r) = (c.left()?, c.right()?);
        if c.op() == "||" {
            return governing(ctx, l).filter(|a| governing(ctx, r).is_some_and(|b| *a == b));
        }
        let first = l.unparen();
        let flag = if first.is(Kind::PrefixUnaryExpression) && first.op() == "!" { first.expr()?.unparen() } else { first };
        let bool_path = flag.is(Kind::Identifier) && ctx.model.ty(flag).is_bool() && is_path(ctx, flag);
        return if bool_path { Some(text(flag)) } else { governing(ctx, l) };
    }
    if let Some((subject, is_null)) = null_test(ctx, c) {
        return (is_null && is_path(ctx, subject)).then(|| text(subject));
    }
    match c.kind() {
        Kind::BinaryExpression if matches!(c.op(), "==" | "<" | ">" | "<=" | ">=") && ctx.model.member(c).is_none_or(|m| !m.is_source()) => {
            let (l, r) = (c.left()?, c.right()?);
            let subject = if ctx.model.constant(r).is_some() { l } else { r };
            let value = if subject == l { r } else { l };
            (ctx.model.constant(value).is_some() && is_path(ctx, subject)).then(|| text(subject))
        }
        Kind::IsExpression | Kind::IsPatternExpression => c.expr().or_else(|| c.left()).filter(|e| is_path(ctx, *e)).map(text),
        _ => None,
    }
}

/// Separate `if` statements exclude each other when the first one leaves, or when both compare a
/// variable the first one does not change with constants.
fn excludes<'a>(ctx: &Ctx<'a, '_>, first: Node<'a>, second: Node<'a>) -> bool {
    if first.child(Field::Alternative).is_some() {
        return true;
    }
    let Some(then) = first.child(Field::Consequence) else { return false };
    let local = |n: Node<'a>| {
        let c = n.condition().map(Node::unparen).filter(|c| c.is(Kind::BinaryExpression) && c.op() == "==")?;
        [c.left()?, c.right()?].into_iter().find_map(|s| ctx.model.local(s.unparen()))
    };
    never_completes(then)
        || local(first)
            .zip(local(second))
            .is_some_and(|(a, b)| a == b && !then.walk().any(|n| ctx.model.local(n) == Some(a) && n.is(Kind::Identifier) && access_of(n) != Use::Read))
}

/// The conditions that follow in the same chain: `else if`, `else { if }`, or the next statement.
fn next_link<'a>(node: Node<'a>) -> Option<Node<'a>> {
    let Some(alternative) = node.child(Field::Alternative) else {
        return node.next_named().filter(|n| n.is(Kind::IfStatement) && node.parent_kind() == Kind::Block);
    };
    let body = alternative.body()?;
    if body.is(Kind::IfStatement) {
        return Some(body);
    }
    let mut inner = body.named();
    inner.next().filter(|i| body.is(Kind::Block) && i.is(Kind::IfStatement) && inner.next().is_none())
}

fn previous_link<'a>(node: Node<'a>) -> Option<Node<'a>> {
    if node.parent_kind() == Kind::Block {
        if let Some(p) = node.prev_named() {
            return Some(p).filter(|p| p.is(Kind::IfStatement) && p.child(Field::Alternative).is_none());
        }
    }
    let clause = node.parent().map(|p| if p.is(Kind::Block) { p.parent().unwrap_or(p) } else { p })?;
    clause.parent().filter(|p| clause.is(Kind::ElseClause) && p.is(Kind::IfStatement) && next_link(*p) == Some(node))
}

/// What the condition compares with, written as patterns.
fn case_labels<'a>(ctx: &Ctx<'a, '_>, condition: Node<'a>, subject: &mut Option<Node<'a>>, labels: &mut Vec<String>) -> Option<()> {
    let c = condition.unparen();
    if c.is(Kind::BinaryExpression) && c.op() == "||" {
        case_labels(ctx, c.left()?, subject, labels)?;
        return case_labels(ctx, c.right()?, subject, labels);
    }
    let (of, label) = if c.is(Kind::IsPatternExpression) {
        let pattern = c.child(Field::Pattern).filter(|p| p.walk().all(|n| ctx.model.declared(n).is_none()))?;
        (c.expr()?, pattern.text().to_string())
    } else {
        let (l, r) = (c.left()?, c.right()?);
        if !c.is(Kind::BinaryExpression)
            || !matches!(c.op(), "==" | "<" | ">" | "<=" | ">=")
            || ctx.model.constant(r).is_none()
            || ctx.model.constant(l).is_some()
        {
            return None;
        }
        // A pattern needs a constant of the same type, and has its own idea of `NaN`.
        let (own, other) = (ctx.model.ty(l).strip_nullable(), ctx.model.ty(r));
        let whole = own.special().is_integral() && !own.is(Special::Char);
        let fits = own.same(other) && !own.is(Special::Single) && !own.is(Special::Double) || whole && r.kind().is_literal() && other.is(Special::Int32);
        if !fits {
            return None;
        }
        (l, if c.op() == "==" { r.text().to_string() } else { format!("{} {}", c.op(), r.text()) })
    };
    if labels.contains(&label) {
        return None;
    }
    subject.get_or_insert(of);
    labels.push(label);
    Some(())
}

/// A `switch` for a chain of `if … else if …`.
fn switch_statement<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, same: &dyn Fn(Node<'a>) -> bool) -> Option<Edit> {
    let indent = ctx.file.indent_at(node.start());
    if node.parent_kind() != Kind::Block || ctx.file.line_col(node.start()).1 as usize != indent.len() {
        return None;
    }
    let (nl, step) = (ctx.file.newline(), if indent.starts_with('\t') { "\t" } else { "    " });
    let mut subject = None;
    let (mut labels, mut sections) = (Vec::new(), String::new());
    let mut section = |head: String, body: Node<'a>| {
        let leaves =
            |b: Node<'a>| b.is(Kind::BreakStatement) && !b.ancestors().take_while(|a| *a != body).any(|a| a.kind().is_loop() || a.is(Kind::SwitchStatement));
        if cslint_rules_base::edits::declares(body) || body == node || body.walk_same_function().any(leaves) {
            return None;
        }
        sections.push_str(&head);
        if body.is(Kind::Block) {
            sections.push_str(&cslint_rules_base::edits::inner_lines(ctx, body, true)?);
        } else {
            sections.push_str(&format!("{indent}{step}{step}{}{nl}", if body.is_single_line() { body.text() } else { return None }));
        }
        let last = if body.is(Kind::Block) { body.named().last() } else { Some(body) };
        if !last.is_some_and(never_completes) {
            sections.push_str(&format!("{indent}{step}{step}break;{nl}"));
        }
        Some(())
    };
    let mut link = Some(node);
    let mut count = 0;
    while let Some(n) = link {
        let before = labels.len();
        case_labels(ctx, n.condition()?, &mut subject, &mut labels)?;
        let head = labels[before..].iter().map(|l| format!("{indent}{step}case {l}:{nl}")).collect();
        section(head, n.child(Field::Consequence)?)?;
        count += 1;
        let rest = n.child(Field::Alternative).and_then(Node::body);
        link = rest.filter(|r| r.is(Kind::IfStatement) && same(*r));
        if let Some(rest) = rest.filter(|_| link.is_none()) {
            section(format!("{indent}{step}default:{nl}"), rest)?;
        }
    }
    let text = format!("switch ({}){nl}{indent}{{{nl}{sections}{indent}}}", subject.filter(|_| count > 1)?.text());
    Some(replace(node, text))
}

fn if_to_switch<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !ctx.project.info.lang_version.at_least(9) || ctx.in_expression_tree(node) {
        return;
    }
    let of = |n: Node<'a>| n.condition().and_then(|c| governing(ctx, c));
    let Some(subject) = of(node) else { return };
    let same = |n: Node<'a>| of(n).is_some_and(|g| g == subject);
    if previous_link(node).is_some_and(|p| same(p) && excludes(ctx, p, node)) || !next_link(node).is_some_and(|n| same(n) && excludes(ctx, node, n)) {
        return;
    }
    // `break` would leave the switch instead of the loop.
    let mut link = Some(node);
    while let Some(n) = link.filter(|n| same(*n)) {
        let leaves = n
            .child(Field::Consequence)
            .into_iter()
            .flat_map(Node::walk_same_function)
            .any(|b| b.is(Kind::BreakStatement) && !b.ancestors().take_while(|a| *a != n).any(|a| a.kind().is_loop() || a.is(Kind::SwitchStatement)));
        if leaves {
            return;
        }
        link = next_link(n);
    }
    let edits = switch_statement(ctx, node, &same).into_iter().collect();
    let message = "These conditions test the same value; a `switch` shows that";
    ctx.report_fix("ConvertIfStatementToSwitchStatement", node.find(Kind::KwIf).unwrap_or(node), message, Safety::Safe, edits);
}

fn empty_section<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let statements: Vec<Node<'a>> = node.named().filter(|n| n.kind().is_statement()).collect();
    let only_default = node.named().filter(|n| n.is_any(&[Kind::CaseLabel, Kind::DefaultLabel])).all(|l| l.is(Kind::DefaultLabel));
    if only_default && matches!(statements[..], [b] if b.is(Kind::BreakStatement)) {
        ctx.report_fix(
            "RedundantEmptySwitchSection",
            node,
            "Without this section the switch does the same",
            Safety::Safe,
            vec![cslint_lint::delete(cslint_rules_base::statements::whole_lines(node))],
        );
    }
}
