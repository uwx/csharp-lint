//! Spaces between the tokens of one line, and what belongs on a line of its own.
//!
//! Every finding is about two neighboring tokens: what separates them, and what ReSharper's default
//! formatting puts there.
use cslint_lint::syntax::{Kind, Node};
use cslint_lint::{Check, Ctx, Edit, Safety};
use std::ops::Range;

pub const CHECKS: &[Check] = &[
    Check {
        ids: &[
            "BadAttributeBracketsSpaces",
            "BadBracesSpaces",
            "BadColonSpaces",
            "BadCommaSpaces",
            "BadGenericBracketsSpaces",
            "BadMemberAccessSpaces",
            "BadParensSpaces",
            "BadSemicolonSpaces",
            "BadSpacesAfterKeyword",
            "BadSquareBracketsSpaces",
            "BadSymbolSpaces",
            "MissingSpace",
            "MultipleSpaces",
            "RedundantSpace",
        ],
        kinds: &[Kind::CompilationUnit],
        run: spaces,
    },
    Check {
        ids: &["BadControlBracesLineBreaks", "BadEmptyBracesLineBreaks", "MissingLinebreak", "MultipleStatementsOnOneLine"],
        kinds: &[
            Kind::Block,
            Kind::SwitchStatement,
            Kind::SwitchSection,
            Kind::ElseClause,
            Kind::CatchClause,
            Kind::FinallyClause,
            Kind::ConditionalExpression,
        ],
        run: lines,
    },
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Gap {
    Space,
    Nothing,
    /// Both are fine.
    Either,
}

const PLAIN: &str = "";

fn spaces<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let mut found: Vec<(&'static str, Range<u32>, Edit)> = Vec::new();
    let mut last: Option<Node<'a>> = None;
    for b in node.leaves() {
        let Some(a) = last.replace(b) else { continue };
        let between = a.end()..b.start();
        let text = ctx.file.slice(between.clone());
        if text.contains('\n') || b.is(Kind::Eof) || text.contains('/') || text.contains('#') {
            trailing_comment(a, text, &mut found);
            continue;
        }
        // Tabs may align columns.
        if text.contains('\t') || inside_interpolated_text(a, b) || broken_later(a, b) {
            continue;
        }
        let (wanted, id) = wanted(a, b);
        match (wanted, text.len()) {
            (Gap::Space, 0) => {
                let id = if id == PLAIN { "MissingSpace" } else { id };
                found.push((id, b.start()..b.start() + 1, Edit { range: between, text: " ".into() }));
            }
            (Gap::Nothing, 1..) => {
                let id = if id == PLAIN { "RedundantSpace" } else { id };
                found.push((id, between.clone(), Edit { range: between, text: String::new() }));
            }
            (Gap::Space | Gap::Either, 2..) => found.push(("MultipleSpaces", between.clone(), Edit { range: between, text: " ".into() })),
            _ => {}
        }
    }
    for (id, at, edit) in found {
        let message = match (id, edit.text.is_empty()) {
            ("MultipleSpaces", _) => "One space is enough here",
            (_, true) => "No space belongs here",
            (_, false) => "A space belongs here",
        };
        ctx.report_fix(id, at, message, Safety::Safe, vec![edit]);
    }
}

/// `F(1);// x`
fn trailing_comment<'a>(a: Node<'a>, text: &str, found: &mut Vec<(&'static str, Range<u32>, Edit)>) {
    let gap = text.len() - text.trim_start_matches(' ').len();
    if !text[gap..].starts_with('/') || a.end() == 0 {
        return;
    }
    let at = a.end()..a.end() + gap as u32;
    match gap {
        0 => found.push(("MissingSpace", at.start..at.start + 1, Edit { range: at, text: " ".into() })),
        1 => {}
        _ => found.push(("MultipleSpaces", at.clone(), Edit { range: at, text: " ".into() })),
    }
}

fn inside_interpolated_text<'a>(a: Node<'a>, b: Node<'a>) -> bool {
    let text = [Kind::StringContent, Kind::InterpolatedStart, Kind::InterpolatedEnd, Kind::InterpolationFormat, Kind::InterpolationAlignment];
    let part = |n: Node<'a>| n.is_any(&text) || n.parent().is_some_and(|p| p.is_any(&[Kind::InterpolationFormat, Kind::InterpolationAlignment]));
    part(a) || part(b)
}

/// A line break belongs here, which [`lines`] and others report.
fn broken_later<'a>(a: Node<'a>, b: Node<'a>) -> bool {
    // Bodies of accessors and functions inside expressions may stay on one line.
    let inline = |p: Node<'a>| p.is(Kind::Block) && p.is_single_line() && is_inline_owner(p);
    let kinds = [Kind::Block, Kind::DeclarationList, Kind::SwitchStatement, Kind::SwitchExpression, Kind::EnumDeclaration];
    let block = |n: Node<'a>| n.parent().is_some_and(|p| !inline(p) && p.is_any(&kinds));
    let brace = |n: Node<'a>| n.is_any(&[Kind::LBrace, Kind::RBrace]) && block(n);
    if brace(a) && !b.is(Kind::KwWhile) || brace(b) {
        return true;
    }
    let keyword = b.is(Kind::KwElse) || b.is_any(&[Kind::KwCatch, Kind::KwFinally]);
    let statement_end = a.is(Kind::Semi) && !b.is(Kind::RBrace) && !a.parent().is_some_and(|p| p.is_any(&[Kind::ForStatement, Kind::AccessorDeclaration]));
    keyword || statement_end || a.is(Kind::Colon) && a.parent().is_some_and(|p| p.is(Kind::LabeledStatement))
}

fn is_inline_owner<'a>(block: Node<'a>) -> bool {
    block.parent().is_some_and(|p| p.is_any(&[Kind::AccessorDeclaration, Kind::LambdaExpression, Kind::AnonymousMethodExpression]))
}

fn is_word<'a>(n: Node<'a>) -> bool {
    n.text().starts_with(|c: char| c.is_alphanumeric() || matches!(c, '_' | '@'))
}

/// Words that take their operand in parentheses without a space.
fn is_call_like<'a>(a: Node<'a>) -> bool {
    a.is_any(&[Kind::KwTypeof, Kind::KwSizeof, Kind::KwNameof, Kind::KwDefault])
        || a.is_any(&[Kind::KwChecked, Kind::KwUnchecked]) && a.parent().is_some_and(|p| p.is(Kind::CheckedExpression))
        || a.text() == "nameof"
        || matches!(a.text(), "__makeref" | "__reftype" | "__refvalue")
}

/// Whether the token is a unary operator before its operand.
fn is_prefix<'a>(a: Node<'a>) -> bool {
    a.parent().is_some_and(|p| p.is(Kind::PrefixUnaryExpression) && p.first_leaf() == a)
}

fn owner<'a>(n: Node<'a>) -> Kind {
    n.parent_kind()
}

/// What belongs between two tokens on one line, and the rule that says so.
fn wanted<'a>(a: Node<'a>, b: Node<'a>) -> (Gap, &'static str) {
    use Gap::{Either, Nothing, Space};
    let (ka, kb) = (a.kind(), b.kind());
    let (pa, pb) = (owner(a), owner(b));
    if kb == Kind::Semi {
        return (Nothing, "BadSemicolonSpaces");
    }
    if ka == Kind::Semi {
        // In the head of a `for`, or between accessors.
        return if kb == Kind::RParen {
            (Nothing, "BadParensSpaces")
        } else if pa == Kind::ForStatement {
            (Space, "BadSemicolonSpaces")
        } else if kb == Kind::RBrace {
            (Space, "BadBracesSpaces")
        } else {
            (Space, PLAIN)
        };
    }
    if ka == Kind::Comma || kb == Kind::Comma {
        // `[,]` and `<,>`
        let empty =
            matches!(ka, Kind::Comma | Kind::LBracket | Kind::Lt | Kind::LBrace) && matches!(kb, Kind::Comma | Kind::RBracket | Kind::Gt | Kind::RBrace);
        return match (empty, kb == Kind::Comma) {
            (true, _) => (Either, PLAIN),
            (_, true) => (Nothing, "BadCommaSpaces"),
            _ => (Space, "BadCommaSpaces"),
        };
    }
    // Member<'a> access.
    let dots = |k: Kind| matches!(k, Kind::Dot | Kind::ColonColon | Kind::Arrow);
    if dots(ka)
        || dots(kb)
        || ka == Kind::Question && kb == Kind::LBracket && pa == Kind::ConditionalAccessExpression
        || kb == Kind::Question && pb == Kind::ConditionalAccessExpression
    {
        let pointer = pa == Kind::FunctionPointerType || pb == Kind::FunctionPointerType;
        return if pointer { (Either, PLAIN) } else { (Nothing, "BadMemberAccessSpaces") };
    }
    if ka == Kind::Question && pa == Kind::ConditionalAccessExpression {
        return (Nothing, "BadMemberAccessSpaces");
    }
    if ka == Kind::DotDot || kb == Kind::DotDot {
        return (Either, PLAIN);
    }
    // Interpolation holes.
    if ka == Kind::InterpolationOpen || kb == Kind::InterpolationClose {
        return (Nothing, PLAIN);
    }
    if ka == Kind::InterpolationClose || kb == Kind::InterpolationOpen {
        return (Either, PLAIN);
    }
    if ka == Kind::LBrace || kb == Kind::RBrace || kb == Kind::LBrace {
        return if ka == Kind::LBrace && kb == Kind::RBrace || matches!(ka, Kind::LParen | Kind::LBracket) {
            (Either, PLAIN)
        } else {
            (Space, "BadBracesSpaces")
        };
    }
    // Square brackets.
    if ka == Kind::LBracket || kb == Kind::RBracket {
        return match if ka == Kind::LBracket { pa } else { pb } {
            Kind::AttributeList => (Nothing, "BadAttributeBracketsSpaces"),
            Kind::CollectionExpression | Kind::ListPattern => (Nothing, PLAIN),
            _ => (Nothing, "BadSquareBracketsSpaces"),
        };
    }
    if ka == Kind::RBracket && pa == Kind::AttributeList {
        return (Either, PLAIN);
    }
    // Round brackets.
    if ka == Kind::LParen || kb == Kind::RParen {
        return (Nothing, "BadParensSpaces");
    }
    if kb == Kind::LBracket {
        return match pb {
            Kind::BracketedParameterList => (Nothing, "BadParensSpaces"),
            Kind::ArrayRankSpecifier if ka == Kind::KwNew || !sized(b) => (Nothing, "BadSquareBracketsSpaces"),
            Kind::ImplicitArrayCreationExpression | Kind::BracketedArgumentList | Kind::ElementAccessExpression => (Nothing, "BadSquareBracketsSpaces"),
            _ => (Either, PLAIN),
        };
    }
    // Colons.
    if ka == Kind::Colon || kb == Kind::Colon {
        let before = kb == Kind::Colon;
        return match if before { pb } else { pa } {
            Kind::BaseList | Kind::ConstructorInitializer | Kind::TypeParameterConstraintsClause => (Space, "BadColonSpaces"),
            Kind::ConditionalExpression => (Space, "BadSymbolSpaces"),
            Kind::Interpolation | Kind::InterpolationFormat => (Either, PLAIN),
            _ => (if before { Nothing } else { Space }, "BadColonSpaces"),
        };
    }
    // Angle brackets.
    let generic = |p: Kind| matches!(p, Kind::TypeArgumentList | Kind::TypeParameterList);
    if kb == Kind::Lt && generic(pb) || ka == Kind::Lt && generic(pa) || kb == Kind::Gt && generic(pb) {
        return (Nothing, "BadGenericBracketsSpaces");
    }
    if matches!(pa, Kind::FunctionPointerType) || matches!(pb, Kind::FunctionPointerType) {
        return (Either, PLAIN);
    }
    if kb == Kind::LParen {
        return before_parenthesis(a, b, pa, pb);
    }
    // Types.
    if kb == Kind::Question && pb == Kind::NullableType {
        return (Nothing, PLAIN);
    }
    if pa == Kind::PointerType || pb == Kind::PointerType {
        return (Either, PLAIN);
    }
    // Operators.
    if is_prefix(a) {
        return (Nothing, "BadSymbolSpaces");
    }
    if pb == Kind::PostfixUnaryExpression && !is_word(b) && b.parent().is_some_and(|p| p.last_leaf() == b) {
        return (Nothing, "BadSymbolSpaces");
    }
    if ka == Kind::RParen && pa == Kind::CastExpression {
        return (Nothing, PLAIN);
    }
    if pa == Kind::OperatorDeclaration || pb == Kind::OperatorDeclaration || a.text() == "operator" {
        return if a.text() == "operator" { (Space, PLAIN) } else { (Either, PLAIN) };
    }
    let symbol = |n: Node<'a>, p: Kind| {
        let assigns =
            matches!(p, Kind::AssignmentExpression | Kind::VariableDeclarator | Kind::Parameter | Kind::AnonymousObjectMember | Kind::EnumMemberDeclaration)
                || matches!(p, Kind::PropertyDeclaration | Kind::AttributeArgument | Kind::UsingDirective | Kind::LetClause)
                || n.is(Kind::Eq);
        let operates = matches!(p, Kind::BinaryExpression | Kind::ConditionalExpression | Kind::RelationalPattern) || n.is(Kind::FatArrow);
        (n.is(Kind::FatArrow) || !is_word(n) && operates, assigns && !is_word(n) && !n.is(Kind::RParen))
    };
    let punctuation = |n: Node<'a>| !is_word(n) && !n.is_any(&[Kind::RParen, Kind::RBracket, Kind::Gt, Kind::Question, Kind::RBrace]) || n.is(Kind::Gt);
    for (n, p) in [(a, pa), (b, pb)] {
        // A type argument list may end with `>`, and literals are no operators.
        let literal = n.kind().is_literal() || n.is_any(&[Kind::StringContent, Kind::InterpolatedStart, Kind::InterpolatedEnd]);
        if literal || n.is(Kind::Gt) && generic(p) || !(punctuation(n) || n.is(Kind::Question) && p == Kind::ConditionalExpression) {
            continue;
        }
        let (operator, assignment) = symbol(n, p);
        // `and <3`: the word before the pattern asks for the space.
        if operator && p == Kind::RelationalPattern && n == b {
            return (Space, if is_word(a) { "BadSpacesAfterKeyword" } else { PLAIN });
        }
        if operator {
            return (Space, "BadSymbolSpaces");
        }
        if assignment {
            return (Space, PLAIN);
        }
    }
    let loops = ka == Kind::RBrace && kb == Kind::KwWhile;
    let filter = pb == Kind::CatchFilterClause;
    let space = is_word(a) && is_word(b) || ka == Kind::RParen && is_word(b) && !filter || loops;
    (if space { Space } else { Either }, PLAIN)
}

/// `new int[1]`, where ReSharper accepts a space.
fn sized<'a>(bracket: Node<'a>) -> bool {
    bracket.parent().is_some_and(|r| r.first_named().is_some())
}

fn before_parenthesis<'a>(a: Node<'a>, b: Node<'a>, pa: Kind, pb: Kind) -> (Gap, &'static str) {
    use Gap::{Either, Nothing, Space};
    if is_call_like(a) && pb != Kind::ParenthesizedExpression || a.text() == "nameof" {
        return (Nothing, "BadSpacesAfterKeyword");
    }
    let list = matches!(pb, Kind::ArgumentList | Kind::ParameterList | Kind::AttributeArgumentList);
    if list && b.parent().is_some_and(|l| l.parent_kind() != Kind::LambdaExpression) {
        return (Nothing, "BadParensSpaces");
    }
    // `async Task<int> (…) => …`
    if pb == Kind::ParameterList && !matches!(a.text(), "async" | "static") {
        let lambda = b.ancestor(Kind::LambdaExpression);
        if lambda.is_some_and(|l| a.start() >= l.start() && !a.is(Kind::RBracket)) {
            return (Space, PLAIN);
        }
    }
    let head = matches!(
        pb,
        Kind::IfStatement
            | Kind::WhileStatement
            | Kind::DoStatement
            | Kind::ForStatement
            | Kind::ForeachStatement
            | Kind::SwitchStatement
            | Kind::LockStatement
            | Kind::UsingStatement
            | Kind::FixedStatement
            | Kind::CatchClause
            | Kind::CatchDeclaration
            | Kind::CatchFilterClause
    );
    if head {
        return (Space, "BadSpacesAfterKeyword");
    }
    let keyword = is_word(a) && !matches!(a.kind(), Kind::Identifier) && a.kind().is_token();
    if keyword && matches!(pb, Kind::ParenthesizedExpression | Kind::TupleExpression | Kind::CastExpression) {
        return (Space, "BadSpacesAfterKeyword");
    }
    if is_prefix(a) {
        return (Nothing, "BadSymbolSpaces");
    }
    if a.is(Kind::RParen) && pa == Kind::CastExpression {
        return (Nothing, PLAIN);
    }
    let operates = matches!(pa, Kind::BinaryExpression | Kind::ConditionalExpression) || a.is(Kind::FatArrow);
    if operates && !is_word(a) && !a.is(Kind::RParen) {
        return (Space, "BadSymbolSpaces");
    }
    if matches!(pa, Kind::AssignmentExpression | Kind::VariableDeclarator) && !is_word(a) {
        return (Space, PLAIN);
    }
    (Either, PLAIN)
}

fn option_covers<'a>(ctx: &Ctx<'a, '_>, key: &str, what: &str) -> bool {
    ctx.option(key).is_none_or(|v| v.split(',').map(str::trim).any(|v| v == "all" || v == "true" || v == what))
}

/// Statements and the braces of control statements get lines of their own.
fn lines<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let same_line = |a: Node<'a>, b: Node<'a>| !ctx.file.slice(a.end()..b.start()).contains('\n');
    // The space between two tokens, or the start of the second.
    let gap = |a: Node<'a>, b: Node<'a>| {
        let space = ctx.file.slice(a.end()..b.start());
        let blank = space.len() - space.trim_end_matches([' ', '\t']).len();
        if blank == 0 { b.start()..b.start() + 1 } else { b.start() - blank as u32..b.start() }
    };
    let mut found: Vec<(&str, Range<u32>)> = Vec::new();
    if node.is_any(&[Kind::ElseClause, Kind::CatchClause, Kind::FinallyClause]) {
        let first = node.first_leaf();
        let key = match node.kind() {
            Kind::ElseClause => "csharp_new_line_before_else",
            Kind::CatchClause => "csharp_new_line_before_catch",
            _ => "csharp_new_line_before_finally",
        };
        if let Some(previous) = first.prev_leaf().filter(|p| p.is(Kind::RBrace) && same_line(*p, first)) {
            if option_covers(ctx, key, "true") {
                cslint_rules_base::layout::own_line(ctx, "MissingLinebreak", previous, first, Some(previous));
            }
        }
        return;
    }
    if node.is(Kind::ConditionalExpression) {
        // Once the expression takes several lines, each branch gets its own.
        let chained = |n: Node<'a>| n.parent().filter(|p| p.is(Kind::ConditionalExpression) && p.named().last() == Some(n));
        let mut top = node;
        while let Some(up) = chained(top) {
            top = up;
        }
        let starts = |m: Node<'a>| m.prev_leaf().filter(|p| same_line(*p, m));
        if let (Some(question), Some(colon)) = (node.find(Kind::Question), node.find(Kind::Colon)) {
            // One that already starts a line shows that the break was chosen by hand; it may end a line, too.
            let ends = |m: Node<'a>| m.next_leaf().is_some_and(|n| !same_line(m, n));
            let (before, after) = (starts(question), starts(colon));
            // The same goes for a chain that starts with `a ? b`.
            let short = top != node && top.find(Kind::Question).is_some_and(|q| starts(q).is_some());
            if let Some(previous) = after.filter(|_| !top.is_single_line() && !short && !ends(question)) {
                found.extend(before.map(|p| ("MissingLinebreak", gap(p, question))));
                found.push(("MissingLinebreak", gap(previous, colon)));
            }
        }
    }
    if node.is(Kind::SwitchSection) {
        let statements: Vec<Node<'a>> = node.named().filter(|n| !n.is_any(&[Kind::CaseLabel, Kind::DefaultLabel])).collect();
        // `case 1: a = 2; break;` may stay together.
        let ending = statements.last().is_some_and(|l| l.is(Kind::BreakStatement));
        let several = statements.len() > 1 + usize::from(ending);
        for s in statements.iter().filter(|_| several && !statements[0].is(Kind::Block)) {
            let first = s.first_leaf();
            if let Some(previous) = first.prev_leaf().filter(|p| same_line(*p, first)) {
                found.push(("MultipleStatementsOnOneLine", gap(previous, first)));
            }
        }
    }
    if node.is_any(&[Kind::ConditionalExpression, Kind::SwitchSection]) {
        for (id, at) in found {
            ctx.report(id, at, "This belongs on a line of its own");
        }
        return;
    }
    let (Some(open), Some(close)) = (node.find(Kind::LBrace), node.find(Kind::RBrace)) else { return };
    let control = node.is(Kind::SwitchStatement)
        || node.parent().is_some_and(|p| {
            matches!(p.kind(), Kind::Block | Kind::SwitchSection | Kind::ElseClause | Kind::CatchClause | Kind::FinallyClause)
                || p.is_any(&[Kind::IfStatement, Kind::ForStatement, Kind::ForeachStatement, Kind::WhileStatement, Kind::DoStatement])
                || p.is_any(&[
                    Kind::TryStatement,
                    Kind::LockStatement,
                    Kind::UsingStatement,
                    Kind::FixedStatement,
                    Kind::CheckedStatement,
                    Kind::UnsafeStatement,
                ])
        });
    let inner: Vec<Node<'a>> = node.named().filter(|n| n.start() > open.start()).collect();
    // Empty bodies of methods, too.
    let body = node.is(Kind::Block) && !is_inline_owner(node) && inner.is_empty();
    if control || body {
        let empty = inner.is_empty() && !ctx.file.has_trivia(open.end()..close.start());
        let id = if empty { "BadEmptyBracesLineBreaks" } else { "BadControlBracesLineBreaks" };
        if let Some(previous) = open.prev_leaf().filter(|p| same_line(*p, open)) {
            let begins = !previous.is_any(&[Kind::LBrace, Kind::Semi, Kind::RBrace]);
            if begins && option_covers(ctx, "csharp_new_line_before_open_brace", "control_blocks") {
                cslint_rules_base::layout::own_line(ctx, id, previous, open, (!same_line(open, close)).then_some(close));
            }
        }
        if empty {
            if same_line(open, close) {
                found.push((id, gap(open, close)));
            }
        } else {
            let (first, last) = (open.next_leaf(), close.prev_leaf());
            if let Some(first) = first.filter(|f| same_line(open, *f)) {
                found.push((id, gap(open, first)));
            }
            if let Some(last) = last.filter(|l| same_line(*l, close)) {
                found.push((id, gap(last, close)));
            }
        }
    }
    if node.is(Kind::Block) {
        for pair in inner.windows(2) {
            let (a, b) = (pair[0].last_leaf(), pair[1].first_leaf());
            if same_line(a, b) {
                found.push(("MultipleStatementsOnOneLine", gap(a, b)));
            }
        }
    }
    for s in node.named().filter(|s| s.is(Kind::LabeledStatement)) {
        if let Some(colon) = s.find(Kind::Colon) {
            if let Some(next) = colon.next_leaf().filter(|n| same_line(colon, *n) && s.contains(*n)) {
                found.push(("MultipleStatementsOnOneLine", gap(colon, next)));
            }
        }
    }
    for (id, at) in found {
        ctx.report(id, at, "This belongs on a line of its own");
    }
}
