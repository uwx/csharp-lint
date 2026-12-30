//! Braces of declarations and expressions, and blank lines, as ReSharper's default formatting has them.
use cslint_lint::syntax::{Kind, Node};
use cslint_lint::{Check, Ctx, Edit, Safety};
use std::ops::Range;

pub const CHECKS: &[Check] = &[
    Check { ids: &["TabsOutsideIndent"], kinds: &[Kind::CompilationUnit], run: tabs_outside_indent },
    Check { ids: &["BadParensLineBreaks"], kinds: &[Kind::ParameterList], run: bad_parens },
    Check { ids: &["BadListLineBreaks"], kinds: &[Kind::EnumDeclaration, Kind::SwitchExpression], run: bad_list },
    Check { ids: &["BadLinqLineBreaks"], kinds: &[Kind::QueryContinuation], run: bad_linq },
    Check {
        ids: &["MultipleTypeMembersOnOneLine"],
        kinds: &[Kind::ClassDeclaration, Kind::StructDeclaration, Kind::InterfaceDeclaration, Kind::RecordDeclaration, Kind::EnumDeclaration],
        run: multiple_members,
    },
    Check {
        ids: &["FunctionComplexityOverflow"],
        kinds: &[Kind::MethodDeclaration, Kind::ConstructorDeclaration, Kind::LocalFunctionStatement],
        run: complexity_overflow,
    },
    Check {
        ids: &["BadDeclarationBracesLineBreaks", "BadEmptyBracesLineBreaks", "BadExpressionBracesLineBreaks", "MissingLinebreak"],
        kinds: &[
            Kind::Block,
            Kind::AccessorList,
            Kind::DeclarationList,
            Kind::EnumDeclaration,
            Kind::InitializerExpression,
            Kind::AnonymousObjectCreationExpression,
            Kind::SwitchExpression,
            Kind::PropertyPatternClause,
        ],
        run: braces,
    },
    Check { ids: &["MissingLinebreak"], kinds: &[Kind::Parameter], run: parameter_attributes },
    Check { ids: &["BadExpressionBracesLineBreaks"], kinds: &[Kind::CollectionExpression], run: brackets },
    Check { ids: &["IncorrectBlankLinesNearBraces", "MissingBlankLines", "RedundantBlankLines"], kinds: &[Kind::CompilationUnit], run: blank_lines },
    Check {
        ids: &["RedundantLinebreak"],
        kinds: &[
            Kind::DoStatement,
            Kind::FieldDeclaration,
            Kind::EnumMemberDeclaration,
            Kind::CompilationUnit,
            Kind::ConditionalExpression,
            Kind::ArgumentList,
        ],
        run: joined_lines,
    },
];

fn tabs_outside_indent<'a>(ctx: &mut Ctx<'a, '_>, _: Node<'a>) {
    let text = ctx.file.text.as_str();
    if text.lines().any(|line| line.starts_with('\t')) {
        return;
    }
    let mut line_start = 0usize;
    for line in text.split_inclusive('\n') {
        let indent_end = line.find(|c: char| c != ' ' && c != '\t').unwrap_or(line.len());
        for (i, c) in line[indent_end..].char_indices() {
            if c == '\t' {
                let at = (line_start + indent_end + i) as u32;
                ctx.report("TabsOutsideIndent", at..at + 1, "A tab is not allowed outside indentation");
            }
        }
        line_start += line.len();
    }
}

fn bad_parens<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.is_single_line() || !node.parent().is_some_and(|p| p.is(Kind::RecordDeclaration)) {
        return;
    }
    let Some(open) = node.find(Kind::LParen) else { return };
    if let Some(first) = node.first_named().filter(|f| same_line(ctx, open, *f)) {
        ctx.report("BadParensLineBreaks", first.range(), "A split list starts on the line after `(`");
    }
}

fn bad_list<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let enum_list = node.is(Kind::EnumDeclaration);
    if !enum_list && node.is_single_line() {
        return;
    }
    let commas: Vec<Node<'a>> = if enum_list { node.walk().filter(|n| n.is(Kind::Comma)).collect() } else { node.find_all(Kind::Comma).collect() };
    for comma in commas {
        let Some(next) = comma.next_leaf() else { continue };
        if same_line(ctx, comma, next) {
            let at = comma.end()..next.start();
            ctx.report("BadListLineBreaks", at, "A comma in a list starts a new line");
        }
    }
}

fn bad_linq<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(into) = node.leaves().find(|l| l.text() == "into") else { return };
    let Some(prev) = into.prev_leaf() else { return };
    if same_line(ctx, prev, into) {
        ctx.report("BadLinqLineBreaks", prev.end()..into.start(), "`into` starts a new query clause on its own line");
    }
}

fn multiple_members<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let body = node.body().unwrap_or(node);
    let members: Vec<Node<'a>> = body.named().filter(|n| n.is_named() && !n.is_any(&[Kind::AttributeList, Kind::Modifier])).collect();
    for pair in members.windows(2) {
        if pair[0].line() == pair[1].line() {
            ctx.report("MultipleTypeMembersOnOneLine", pair[1].first_leaf().range(), "Put each type member on its own line");
        }
    }
}

fn complexity_overflow<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(body) = node.body() else { return };
    let branches = body
        .walk()
        .filter(|n| {
            n.is_any(&[
                Kind::IfStatement,
                Kind::ForStatement,
                Kind::ForeachStatement,
                Kind::WhileStatement,
                Kind::DoStatement,
                Kind::SwitchSection,
                Kind::CatchClause,
                Kind::ConditionalExpression,
            ]) || n.is(Kind::BinaryExpression) && matches!(n.op(), "&&" | "||" | "??")
        })
        .count();
    if branches > 20 {
        let at = node.name().unwrap_or_else(|| node.first_leaf());
        ctx.report("FunctionComplexityOverflow", at.range(), "The function body is too complex to analyze precisely");
    }
}

fn covers<'a>(ctx: &Ctx<'a, '_>, what: &str) -> bool {
    ctx.option("csharp_new_line_before_open_brace").is_none_or(|v| v.split(',').map(str::trim).any(|v| v == "all" || v == what))
}

fn same_line<'a>(ctx: &Ctx<'a, '_>, a: Node<'a>, b: Node<'a>) -> bool {
    !ctx.file.slice(a.end()..b.start()).contains('\n')
}

/// The space between two tokens, or the start of the second.
fn gap<'a>(ctx: &Ctx<'a, '_>, a: Node<'a>, b: Node<'a>) -> Range<u32> {
    let space = ctx.file.slice(a.end()..b.start());
    let blank = (space.len() - space.trim_end_matches([' ', '\t']).len()) as u32;
    if blank == 0 { b.start()..b.start() + 1 } else { b.start() - blank..b.start() }
}

/// Reports a token that should start a line. It is moved there with the indentation of `guide`,
/// a token that starts its own line already.
pub fn own_line<'a>(ctx: &mut Ctx<'a, '_>, id: &'static str, a: Node<'a>, b: Node<'a>, guide: Option<Node<'a>>) {
    let message = "This belongs on a line of its own";
    let at = gap(ctx, a, b);
    let indent = guide.and_then(|g| {
        let line = ctx.file.line_range(ctx.file.line_col(g.start()).0).start;
        Some(ctx.file.slice(line..g.start())).filter(|i| i.trim().is_empty())
    });
    match indent {
        Some(indent) if !ctx.file.has_trivia(a.end()..b.start()) => {
            let text = format!("{}{indent}", ctx.file.newline());
            ctx.report_fix(id, at, message, Safety::Safe, vec![Edit { range: a.end()..b.start(), text }]);
        }
        _ => ctx.report(id, at, message),
    }
}

/// `[Long(1)] int a` in a list of parameters that takes several lines.
fn parameter_attributes<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(last) = node.find_all(Kind::AttributeList).last() else { return };
    let long = last.end() - last.start() > LONGEST_INLINE_ATTRIBUTE;
    if let Some(next) = last.last_leaf().next_leaf().filter(|n| long && same_line(ctx, last.last_leaf(), *n)) {
        if node.parent().is_some_and(|l| !l.is_single_line()) {
            own_line(ctx, "MissingLinebreak", last.last_leaf(), next, Some(node.first_leaf()));
        }
    }
}

/// `x = [` with its elements below, and `[a,` or `b]` in a collection of several lines.
fn brackets<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (open, close) = (node.first_leaf(), node.last_leaf());
    if same_line(ctx, open, close) || !close.is(Kind::RBracket) {
        return;
    }
    let assigned = node.parent().is_some_and(|p| p.is_any(&[Kind::VariableDeclarator, Kind::AssignmentExpression, Kind::PropertyDeclaration]));
    let mut found = Vec::new();
    found.extend(open.prev_leaf().filter(|p| assigned && same_line(ctx, *p, open)).map(|p| (p, open)));
    found.extend(open.next_leaf().filter(|n| same_line(ctx, open, *n)).map(|n| (open, n)));
    found.extend(close.prev_leaf().filter(|p| same_line(ctx, *p, close)).map(|p| (p, close)));
    for (a, b) in found {
        let guide = (b == open).then_some(close);
        own_line(ctx, "BadExpressionBracesLineBreaks", a, b, guide);
    }
}

fn braces<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(open), Some(close)) = (node.find(Kind::LBrace), node.find(Kind::RBrace)) else { return };
    let Some(owner) = node.parent() else { return };
    let single = same_line(ctx, open, close);
    let function = owner.is_any(&[Kind::LambdaExpression, Kind::AnonymousMethodExpression]);
    let empty = open.next_leaf() == Some(close) && !ctx.file.has_trivia(open.end()..close.start());
    let (id, option) = match node.kind() {
        Kind::Block if function => ("BadExpressionBracesLineBreaks", "lambdas"),
        Kind::Block if owner.is(Kind::AccessorDeclaration) => ("BadDeclarationBracesLineBreaks", "accessors"),
        Kind::Block if owner.kind().is_member_declaration() || owner.is(Kind::LocalFunctionStatement) => ("BadDeclarationBracesLineBreaks", "methods"),
        Kind::Block => return,
        Kind::AccessorList => ("BadDeclarationBracesLineBreaks", "properties"),
        Kind::DeclarationList | Kind::EnumDeclaration => ("BadDeclarationBracesLineBreaks", "types"),
        _ => ("BadExpressionBracesLineBreaks", "object_collection_array_initializers"),
    };
    // `{ get; set; }`, `{ 1, 2 }` and short accessors may stay on one line.
    let several = function && node.named().count() > 1;
    let bodies = node.is(Kind::AccessorList) && node.named().any(|a| a.has(Kind::Block));
    let stays = match node.kind() {
        Kind::AccessorList => !bodies,
        Kind::Block => (function || owner.is(Kind::AccessorDeclaration)) && !several,
        Kind::InitializerExpression | Kind::AnonymousObjectCreationExpression | Kind::SwitchExpression | Kind::PropertyPatternClause => true,
        _ => false,
    };
    let header = open.prev_leaf().filter(|p| same_line(ctx, *p, open));
    if empty {
        // Empty methods are covered with the other empty blocks.
        let types = node.is_any(&[Kind::DeclarationList, Kind::EnumDeclaration]);
        let accessor = node.is(Kind::Block) && owner.is(Kind::AccessorDeclaration) && !single;
        if let Some(previous) = header.filter(|_| (types || accessor) && covers(ctx, option)) {
            let id = if types { id } else { "BadEmptyBracesLineBreaks" };
            own_line(ctx, id, previous, open, (!single).then_some(close));
        }
        if types && single {
            own_line(ctx, "BadEmptyBracesLineBreaks", open, close, None);
        }
        return;
    }
    if single && stays {
        return;
    }
    if bodies {
        let accessors: Vec<Node<'a>> = node.named().collect();
        for pair in accessors.windows(2) {
            let (a, b) = (pair[0].last_leaf(), pair[1].first_leaf());
            if same_line(ctx, a, b) {
                own_line(ctx, "MissingLinebreak", a, b, None);
            }
        }
    }
    let mut found = Vec::new();
    if let Some(previous) = header.filter(|_| covers(ctx, option)) {
        let nested = node.is(Kind::InitializerExpression) && previous.is_any(&[Kind::LBrace, Kind::Comma, Kind::LParen]);
        if !nested {
            found.push((previous, open));
        }
    }
    found.extend(open.next_leaf().filter(|n| same_line(ctx, open, *n)).map(|n| (open, n)));
    found.extend(close.prev_leaf().filter(|p| same_line(ctx, *p, close)).map(|p| (p, close)));
    for (a, b) in found {
        let guide = (b == open && !single).then_some(close);
        own_line(ctx, id, a, b, guide);
    }
}

struct Lines<'a> {
    text: Vec<&'a str>,
}

impl Lines<'_> {
    fn is_blank(&self, line: u32) -> bool {
        self.text.get(line as usize).is_some_and(|l| l.trim().is_empty())
    }
}

/// The first line of a node with its documentation. Other comments belong to what is above them.
fn first_line<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, lines: &Lines<'a>) -> u32 {
    let mut line = ctx.file.line_col(node.start()).0;
    while line > 0 && lines.text[line as usize - 1].trim_start().starts_with("///") {
        line -= 1;
    }
    line
}

fn blank_lines<'a>(ctx: &mut Ctx<'a, '_>, root: Node<'a>) {
    let lines = Lines { text: ctx.file.text.split('\n').collect() };
    let line_of = |at: u32| ctx.file.line_col(at).0;
    // What stands at the start of a line, for the position of a finding.
    let place = |line: u32| {
        let start = ctx.file.line_range(line).start;
        let text = lines.text[line as usize];
        let indent = (text.len() - text.trim_start_matches([' ', '\t']).len()) as u32;
        if indent == 0 { start..start + 1 } else { start..start + indent }
    };
    let mut found: Vec<(&str, Range<u32>, Edit, &str)> = Vec::new();
    let newline = ctx.file.newline();
    let mut missing = |line: u32| {
        let at = ctx.file.line_range(line).start;
        found.push(("MissingBlankLines", place(line), Edit { range: at..at, text: newline.into() }, "A blank line belongs above this one"));
    };
    for node in root.walk() {
        let children: Vec<Node<'a>> = match node.kind() {
            Kind::Block | Kind::SwitchSection => node.named().filter(|n| !n.is_any(&[Kind::CaseLabel, Kind::DefaultLabel])).collect(),
            Kind::DeclarationList | Kind::CompilationUnit | Kind::EnumDeclaration | Kind::FileScopedNamespaceDeclaration => {
                node.named().filter(|n| n.kind().is_member_declaration() || n.kind().is_type_declaration() || is_namespace_part(*n)).collect()
            }
            _ => continue,
        };
        for pair in children.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let next = line_of(a.end()) + 1;
            if next > line_of(b.start()) || lines.is_blank(next) || lines.text[next as usize].trim_start().starts_with('#') {
                continue;
            }
            let wanted = if node.is_any(&[Kind::Block, Kind::SwitchSection]) {
                is_block_statement(a) || b.is(Kind::LocalFunctionStatement) && line_of(b.start()) != line_of(b.end())
            } else {
                apart(ctx, a, b, &lines)
            };
            if wanted {
                missing(next);
            }
        }
        if node.is(Kind::FileScopedNamespaceDeclaration) {
            let next = node.find(Kind::Semi).map(|s| line_of(s.end()) + 1);
            if let Some(next) = next.filter(|n| *n < lines.text.len() as u32 && !lines.is_blank(*n)) {
                missing(next);
            }
        }
    }
    // The comment that heads a file, and regions.
    let head = lines.text.iter().take_while(|l| l.trim_start_matches('\u{feff}').trim_start().starts_with("//")).count() as u32;
    let documented = head > 0 && lines.text[head as usize - 1].trim_start().starts_with("///");
    if head > 0 && !documented && head < lines.text.len() as u32 && !lines.is_blank(head) {
        missing(head);
    }
    for (i, text) in lines.text.iter().enumerate().map(|(i, t)| (i as u32, t.trim_start())) {
        let (opens, closes) = (text.starts_with("#region"), text.starts_with("#endregion"));
        let filled = |line: u32| (line as usize) < lines.text.len() && !lines.is_blank(line);
        if (opens || closes) && filled(i + 1) && !lines.text[i as usize + 1].trim_start().starts_with('}') {
            missing(i + 1);
        }
        if (opens || closes) && i > 0 && filled(i - 1) && !lines.text[i as usize - 1].trim_end().ends_with('{') {
            let above = lines.text[i as usize - 1].trim_start();
            // Reported with the other region already.
            if !above.starts_with("#region") && !above.starts_with("#endregion") {
                missing(i);
            }
        }
    }
    // Blank lines next to braces.
    for leaf in root.leaves().filter(|l| l.is_any(&[Kind::LBrace, Kind::RBrace])) {
        let line = line_of(leaf.start());
        if leaf.is(Kind::LBrace) {
            let mut next = line + 1;
            while lines.is_blank(next) && next + 1 < lines.text.len() as u32 {
                next += 1;
            }
            let last_on_line = ctx.file.slice(leaf.end()..ctx.file.line_range(line).end).trim().is_empty();
            if last_on_line && next > line + 1 {
                let range = ctx.file.line_range(line + 1).start..ctx.file.line_range(next).start;
                found.push(("IncorrectBlankLinesNearBraces", place(next), Edit { range, text: String::new() }, "No blank line belongs after a brace"));
            }
        } else {
            let first_on_line = ctx.file.slice(ctx.file.line_range(line).start..leaf.start()).trim().is_empty();
            let mut above = line;
            while above > 0 && lines.is_blank(above - 1) {
                above -= 1;
            }
            let opened = above > 0 && lines.text[above as usize - 1].trim_end().ends_with('{');
            if first_on_line && above < line && !opened {
                let range = ctx.file.line_range(above).start..ctx.file.line_range(line).start;
                found.push(("IncorrectBlankLinesNearBraces", place(line), Edit { range, text: String::new() }, "No blank line belongs before a brace"));
            }
        }
    }
    // A documentation comment belongs to what follows it.
    for c in ctx.file.comments_in(root.start()..ctx.file.text.len() as u32).filter(|c| c.doc) {
        let line = line_of(c.end.saturating_sub(1));
        let mut next = line + 1;
        while lines.is_blank(next) && next + 1 < lines.text.len() as u32 {
            next += 1;
        }
        let text = lines.text[next as usize].trim_start();
        let heads_file = text.starts_with("using") || text.starts_with("namespace");
        if next > line + 1 && !heads_file && !text.starts_with("//") && !text.starts_with('}') && !text.starts_with('#') && !text.is_empty() {
            let range = ctx.file.line_range(line + 1).start..ctx.file.line_range(next).start;
            found.push(("RedundantBlankLines", place(next), Edit { range, text: String::new() }, "The comment above belongs to this declaration"));
        }
    }
    // At most two blank lines in a row.
    let mut run = 0;
    for line in 0..lines.text.len() as u32 {
        if lines.is_blank(line) {
            run += 1;
            continue;
        }
        let text = lines.text[line as usize].trim_start();
        let after_brace = line > run && lines.text[(line - run) as usize - 1].trim_end().ends_with('{');
        if run > 2 && line > run && !text.starts_with('}') && !after_brace {
            let range = ctx.file.line_range(line - run + 2).start..ctx.file.line_range(line).start;
            found.push(("RedundantBlankLines", place(line), Edit { range, text: String::new() }, "Two blank lines are enough"));
        }
        run = 0;
    }
    for (id, at, edit, message) in found {
        ctx.report_fix(id, at, message, Safety::Safe, vec![edit]);
    }
}

fn is_namespace_part<'a>(n: Node<'a>) -> bool {
    n.is_any(&[Kind::UsingDirective, Kind::AttributeList, Kind::NamespaceDeclaration, Kind::FileScopedNamespaceDeclaration, Kind::EnumMemberDeclaration])
}

/// A statement that ends with a block of its own.
fn is_block_statement<'a>(n: Node<'a>) -> bool {
    let control = [
        Kind::IfStatement,
        Kind::ForStatement,
        Kind::ForeachStatement,
        Kind::WhileStatement,
        Kind::DoStatement,
        Kind::SwitchStatement,
        Kind::TryStatement,
        Kind::LockStatement,
        Kind::UsingStatement,
        Kind::FixedStatement,
        Kind::CheckedStatement,
        Kind::UnsafeStatement,
        Kind::LocalFunctionStatement,
    ];
    let looped = n.is(Kind::DoStatement) && n.body().is_some_and(|b| b.is(Kind::Block));
    if n.is(Kind::IfStatement) {
        // One branch with braces is enough.
        return n.named().any(|part| {
            let branch = if part.is(Kind::ElseClause) { part.named().last() } else { Some(part) };
            branch.is_some_and(|b| b.is(Kind::Block) || b.is(Kind::IfStatement) && is_block_statement(b))
        });
    }
    n.is_any(&control) && (looped || n.last_leaf().is(Kind::RBrace))
}

/// Whether two declarations need a blank line between them.
fn apart<'a>(ctx: &Ctx<'a, '_>, a: Node<'a>, b: Node<'a>, lines: &Lines<'a>) -> bool {
    let using = |n: Node<'a>| n.is(Kind::UsingDirective);
    if using(a) || using(b) {
        return using(a) != using(b);
    }
    if a.is(Kind::AttributeList) && b.is(Kind::AttributeList) {
        return false;
    }
    let types = |n: Node<'a>| n.kind().is_type_declaration() || n.is_any(&[Kind::DelegateDeclaration, Kind::NamespaceDeclaration]);
    // Members on one line may be grouped. A comment below a member counts as part of it.
    let commented = |n: Node<'a>| {
        let below = ctx.file.line_col(n.end()).0 as usize + 1;
        lines.text.get(below).is_some_and(|l| {
            l.trim_start().starts_with("//") && !l.trim_start().starts_with("///") || l.trim_start().starts_with("/*") && !l.trim_start().starts_with("/**")
        })
    };
    let large = |n: Node<'a>| types(n) || commented(n) || first_line(ctx, n, lines) != ctx.file.line_col(n.end()).0;
    let below = lines.text[ctx.file.line_col(a.end()).0 as usize + 1].trim_start();
    if below.starts_with("/**") {
        return true;
    }
    if a.is(Kind::EnumMemberDeclaration) {
        return commented(a) || first_line(ctx, b, lines) != ctx.file.line_col(b.end()).0;
    }
    large(a) || large(b)
}

/// Longer attributes keep a line of their own.
const LONGEST_INLINE_ATTRIBUTE: u32 = 38;

/// `} while (…);` and attributes of fields stay on the line before.
fn joined_lines<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.is(Kind::CompilationUnit) {
        let first = node.first_leaf();
        let start = u32::from(ctx.file.text.starts_with('\u{feff}')) * 3;
        let above = ctx.file.slice(start..first.start());
        if above.contains('\n') && above.trim().is_empty() {
            let edits = vec![Edit { range: start..first.start(), text: String::new() }];
            ctx.report_fix("RedundantLinebreak", first.start()..first.start() + 1, "The file starts with a blank line", Safety::Safe, edits);
        }
        return;
    }
    let pair = if node.is(Kind::DoStatement) {
        node.find(Kind::KwWhile).and_then(|w| Some((w.prev_leaf().filter(|p| p.is(Kind::RBrace))?, w)))
    } else if node.is(Kind::ConditionalExpression) {
        // `a ? b :` with `c` below.
        let question = node.find(Kind::Question).and_then(|q| Some((q, q.next_leaf()?)));
        let inline = question.is_some_and(|(q, next)| same_line(ctx, q, next));
        node.find(Kind::Colon).filter(|_| inline).and_then(|c| Some((c, c.next_leaf()?)))
    } else if node.is(Kind::ArgumentList) {
        // `F(` with a single lambda expression below.
        let mut arguments = node.named();
        let only = arguments.next().filter(|_| arguments.next().is_none());
        let lambda = only.and_then(|a| a.named().last()).filter(|l| l.is(Kind::LambdaExpression));
        lambda.map(|l| (node.first_leaf(), l.first_leaf()))
    } else {
        let last = node.find_all(Kind::AttributeList).last();
        last.filter(|l| l.end() - l.start() <= LONGEST_INLINE_ATTRIBUTE).and_then(|l| Some((l.last_leaf(), l.last_leaf().next_leaf()?)))
    };
    let Some((a, b)) = pair else { return };
    if !same_line(ctx, a, b) && !ctx.file.has_trivia(a.end()..b.start()) {
        let indent = gap(ctx, a, b);
        ctx.report_fix("RedundantLinebreak", indent, "This fits on the line above", Safety::Safe, vec![Edit { range: a.end()..b.start(), text: " ".into() }]);
    }
}
