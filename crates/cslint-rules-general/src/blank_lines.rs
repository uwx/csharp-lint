//! `IDE200x` rules about blank lines and line breaks. All of them are off until their option asks for them.
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx, Edit, Safety, delete, whitespace};

pub const CHECKS: &[Check] = &[
    Check { ids: &["IDE0055"], kinds: &[Kind::CompilationUnit], run: formatting },
    Check { ids: &["IDE2000"], kinds: &[Kind::CompilationUnit], run: blank_lines },
    Check { ids: &["IDE2001"], kinds: &[Kind::CompilationUnit], run: shared_lines },
    Check { ids: &["IDE2002"], kinds: &[Kind::CompilationUnit], run: closing_braces },
    Check { ids: &["IDE2003"], kinds: &[Kind::Block, Kind::SwitchStatement], run: after_block },
    Check { ids: &["IDE2004"], kinds: &[Kind::ConstructorInitializer], run: initializer_colon },
    Check { ids: &["IDE2005"], kinds: &[Kind::ConditionalExpression], run: conditional_tokens },
    Check { ids: &["IDE2006"], kinds: &[Kind::ArrowExpressionClause], run: arrow },
];

/// Whitespace that `dotnet format` would change.
fn formatting<'a>(ctx: &mut Ctx<'a, '_>, _: Node<'a>) {
    if !ctx.file.errors.is_empty() {
        return;
    }
    let style = whitespace::Style::read(|key| ctx.option(key));
    for (range, text) in whitespace::changes(ctx.file, &style) {
        ctx.report_fix("IDE0055", range.clone(), "The formatting differs from the style of the project", Safety::Safe, vec![Edit { range, text }]);
    }
}

/// The experimental options allow everything unless they are set to `false`.
fn forbids<'a>(ctx: &Ctx<'a, '_>, key: &str) -> bool {
    ctx.option(key).is_some_and(|v| v.eq_ignore_ascii_case("false"))
}

fn blank_lines<'a>(ctx: &mut Ctx<'a, '_>, root: Node<'a>) {
    if !forbids(ctx, "dotnet_style_allow_multiple_blank_lines_experimental") {
        return;
    }
    let text = &ctx.file.text;
    // Blank lines inside of string literals are content.
    let literals: Vec<_> = root.leaves().filter(|l| l.text().contains('\n')).map(Node::range).collect();
    let mut found = Vec::new();
    let mut run: Option<(u32, u32, u32)> = None;
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        let (start, end) = (at, at + line.len() as u32);
        at = end;
        let blank = line.trim().is_empty() && !literals.iter().any(|l| l.start < start && end <= l.end);
        match (&mut run, blank) {
            (Some((_, last, count)), true) => {
                *last = end;
                *count += 1;
            }
            (None, true) => run = Some((start, end, 1)),
            (_, false) => found.extend(run.take().filter(|r| r.2 > 1)),
        }
    }
    let newline = ctx.file.newline();
    for (start, end, _) in found {
        let edits = vec![Edit { range: start..end, text: newline.to_string() }];
        ctx.report_fix("IDE2000", start..start, "One blank line is enough", Safety::Safe, edits);
    }
}

/// Statements that share a line with whatever comes before them.
fn shared_lines<'a>(ctx: &mut Ctx<'a, '_>, root: Node<'a>) {
    if !forbids(ctx, "csharp_style_allow_embedded_statements_on_same_line_experimental") {
        return;
    }
    let mut found = Vec::new();
    collect(root, None, &mut found);
    for n in found {
        let edits = n.prev_leaf().filter(|_| n.prev_leaf().is_some_and(|p| ctx.file.slice(p.end()..n.start()).trim().is_empty())).map_or(vec![], |p| {
            let indent = ctx.file.indent_at(n.start());
            let step = if indent.starts_with('\t') { "\t" } else { "    " };
            vec![Edit { range: p.end()..n.start(), text: format!("{}{indent}{step}", ctx.file.newline()) }]
        });
        ctx.report_fix("IDE2001", n, "Start the statement on its own line", Safety::Safe, edits);
    }
}

/// `{ return x; }` may stay on one line when it is the body of a member or a lambda.
fn is_short_body<'a>(block: Node<'a>) -> bool {
    let mut statements = block.named();
    let (Some(first), None) = (statements.next(), statements.next()) else { return false };
    let embeds = first.is_any(&[
        Kind::IfStatement,
        Kind::WhileStatement,
        Kind::ForStatement,
        Kind::ForeachStatement,
        Kind::DoStatement,
        Kind::UsingStatement,
        Kind::LockStatement,
        Kind::FixedStatement,
    ]);
    let body = block.parent().is_none_or(|p| p.is(Kind::LocalFunctionStatement) || !owns_statements(p));
    body && block.is_single_line() && !embeds
}

/// Whether the statements below `n` are part of a larger statement rather than the body of a function.
fn owns_statements<'a>(n: Node<'a>) -> bool {
    n.kind().is_statement() || n.is_any(&[Kind::ElseClause, Kind::CatchClause, Kind::FinallyClause, Kind::SwitchSection])
}

/// `line` is the line of an enclosing statement that has been reported: moving that one comes first.
fn collect<'a>(node: Node<'a>, line: Option<u32>, found: &mut Vec<Node<'a>>) {
    let list = node.is_any(&[Kind::Block, Kind::SwitchSection, Kind::LabeledStatement]);
    for n in node.named() {
        let checked = if n.is(Kind::Block) {
            !list && !node.is_any(&[Kind::LocalFunctionStatement, Kind::CatchClause, Kind::FinallyClause]) && owns_statements(node)
        } else if node.is(Kind::Block) {
            n.kind().is_statement() && !is_short_body(node)
        } else {
            n.kind().is_statement() && !list && !node.is(Kind::GlobalStatement) && !(n.is(Kind::IfStatement) && node.is(Kind::ElseClause))
        };
        let reported = checked && line != Some(n.line()) && n.prev_leaf().is_some_and(|p| p.end_line() == n.line());
        if reported {
            found.push(n);
        }
        collect(n, if reported { Some(n.line()) } else { line }, found);
    }
}

fn has_blank_line<'a>(ctx: &Ctx<'a, '_>, from: u32, to: u32) -> bool {
    from < to && ctx.file.slice(from..to).split('\n').skip(1).any(|l| l.trim().is_empty() && ctx.file.slice(from..to).matches('\n').count() > 1)
}

/// Closing braces with nothing but blank lines between them.
fn closing_braces<'a>(ctx: &mut Ctx<'a, '_>, root: Node<'a>) {
    if !forbids(ctx, "csharp_style_allow_blank_lines_between_consecutive_braces_experimental") {
        return;
    }
    let mut found = Vec::new();
    let mut previous: Option<Node<'a>> = None;
    for leaf in root.leaves().filter(|l| l.start() < l.end()) {
        if let Some(p) = previous.replace(leaf).filter(|p| p.text() == "}" && leaf.text() == "}") {
            let gap = ctx.file.slice(p.end()..leaf.start());
            // A comment may follow the first brace on its line.
            let Some(line) = gap.find('\n').map(|i| i + 1) else { continue };
            let below = &gap[line..];
            if let (true, Some(last)) = (below.trim().is_empty(), below.rfind('\n')) {
                let from = p.end() + line as u32;
                found.push((leaf, delete(from..from + last as u32 + 1)));
            }
        }
    }
    for (brace, edit) in found {
        ctx.report_fix("IDE2002", brace, "No blank line between closing braces", Safety::Safe, vec![edit]);
    }
}

fn after_block<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !forbids(ctx, "dotnet_style_allow_statement_immediately_after_block_experimental") {
        return;
    }
    // The outermost statement that ends with this block.
    let Some(statement) =
        node.ancestors().take_while(|a| a.end() == node.end()).chain([node]).filter(|a| a.kind().is_statement()).max_by_key(|a| a.end() - a.start())
    else {
        return;
    };
    let close = node.last_leaf();
    let Some(next) = statement.next_named().filter(|n| n.kind().is_statement() && close.text() == "}") else { return };
    let gap = ctx.file.slice(close.end()..next.start());
    if gap.matches('\n').count() == 1 {
        let newline = ctx.file.newline();
        let edits = vec![Edit { range: close.end()..close.end(), text: newline.to_string() }];
        ctx.report_fix("IDE2003", close, "Leave a blank line after the block", Safety::Safe, edits);
    }
}

fn initializer_colon<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let colon = node.first_leaf();
    let colon = if colon.text() == ":" { Some(colon) } else { node.prev_leaf().filter(|l| l.text() == ":") };
    let Some(colon) = colon.filter(|_| forbids(ctx, "csharp_style_allow_blank_line_after_colon_in_constructor_initializer_experimental")) else { return };
    if let Some(next) = colon.next_leaf().filter(|n| has_blank_line(ctx, colon.end(), n.start())) {
        ctx.report_fix("IDE2004", colon, "No blank line after the colon", Safety::Safe, cslint_rules_base::edits::close_gap(ctx, colon, next));
    }
}

fn conditional_tokens<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !forbids(ctx, "csharp_style_allow_blank_line_after_token_in_conditional_expression_experimental") {
        return;
    }
    let branches = [Field::Consequence, Field::Alternative].into_iter().filter_map(|f| node.child(f));
    let token = branches.filter_map(|b| Some((b.first_leaf().prev_leaf()?, b))).find(|(t, b)| has_blank_line(ctx, t.end(), b.start()));
    if let Some((token, next)) = token {
        ctx.report_fix(
            "IDE2005",
            token,
            format!("No blank line after `{}`", token.text()),
            Safety::Safe,
            cslint_rules_base::edits::close_gap(ctx, token, next),
        );
    }
}

fn arrow<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !forbids(ctx, "csharp_style_allow_blank_line_after_token_in_arrow_expression_clause_experimental") {
        return;
    }
    let arrow = node.first_leaf();
    if let Some(next) = arrow.next_leaf().filter(|n| has_blank_line(ctx, arrow.end(), n.start())) {
        ctx.report_fix("IDE2006", arrow, "No blank line after `=>`", Safety::Safe, cslint_rules_base::edits::close_gap(ctx, arrow, next));
    }
}
