//! Indentation as ReSharper checks it: each line is compared with the line its construct starts on.
//!
//! The first line inside a construct should be one step deeper than the construct, later ones should
//! line up with the first. Which rule reports a line depends on the kind of region it is in, or on the
//! region that ended right above it.
use cslint_lint::syntax::{DirectiveKind, Kind, Node};
use cslint_lint::{Check, Ctx, Edit, Safety};
use std::collections::HashMap;
use std::ops::Range;

const DECLARATION: &str = "BadDeclarationBracesIndent";
const CONTROL: &str = "BadControlBracesIndent";
const EXPRESSION: &str = "BadExpressionBracesIndent";
const NAMESPACE: &str = "BadNamespaceBracesIndent";
const SWITCH: &str = "BadSwitchBracesIndent";
const CONTINUATION: &str = "MissingIndent";
const SIBLING: &str = "BadIndent";
const PREPROCESSOR: &str = "BadPreprocessorIndent";
const SIZE: &str = "WrongIndentSize";
const OUTDENT: &str = "OutdentIsOffPrevLevel";
/// Reported together with the statement after it, by another check.
const CHILD: &str = "BadChildStatementIndent";

pub const CHECKS: &[Check] = &[Check {
    ids: &[
        "BadControlBracesIndent",
        "BadDeclarationBracesIndent",
        "BadExpressionBracesIndent",
        "BadIndent",
        "BadNamespaceBracesIndent",
        "BadPreprocessorIndent",
        "BadSwitchBracesIndent",
        "MissingIndent",
        "OutdentIsOffPrevLevel",
        "TabsAndSpacesMismatch",
        "WrongIndentSize",
    ],
    kinds: &[Kind::CompilationUnit],
    run: indentation,
}];

const MESSAGE: &str = "This line is not indented like its surroundings";
const OUTDENT_MESSAGE: &str = "The indent level is not restored";

/// The kind of a group that switch sections are in.
const SECTIONS: u8 = 6;
/// The kind of a group for the links of a call chain.
const LINKS: u8 = 7;

/// What was found out about a line of code.
struct Line {
    /// Its indentation, and the one it should have had.
    columns: [u32; 2],
    /// The rule for a line that returns from here to an outer level.
    region: Option<&'static str>,
    /// The construct whose parts are lined up with each other here.
    group: Option<Group>,
    /// It is the first of these parts.
    first: bool,
    /// The column of the construct itself.
    base: u32,
}

type Group = (u32, u32, u8);

struct Parts {
    /// The column of the construct.
    base: u32,
    /// The columns that its parts may start in.
    columns: Vec<u32>,
}

#[derive(Default)]
struct State {
    lines: HashMap<u32, Line>,
    groups: HashMap<Group, Parts>,
    /// Moves a block below `if` and the like back; reported with the line that follows the block.
    misplaced: Option<(u32, Vec<Edit>)>,
}

/// Where a line belongs.
enum Place<'a> {
    /// `{` or a keyword such as `else`, lined up with the start of its construct.
    Level { of: Reference<'a>, region: Option<&'static str> },
    /// The end of a construct.
    Close { of: Reference<'a>, region: &'static str },
    /// One of several parts, usually a step deeper than the construct.
    Part { of: Reference<'a>, group: Group, region: &'static str },
    /// Not checked.
    Free,
}

#[derive(Clone, Copy)]
enum Reference<'a> {
    /// Some steps deeper than the line of this position.
    Line(u32, u32),
    /// Some steps deeper than this token.
    Column(Node<'a>, u32),
    /// Not indented.
    Root,
}

fn indentation<'a>(ctx: &mut Ctx<'a, '_>, root: Node<'a>) {
    let step = ctx.option("indent_size").and_then(|v| v.parse().ok()).unwrap_or(4);
    let tabs = ctx.option("indent_style").is_some_and(|v| v == "tab");
    let mut directives: Vec<Range<u32>> = Vec::new();
    for d in &ctx.file.directives {
        let from = d.start - ctx.file.line_col(d.start).1;
        let blank = ctx.file.slice(from..d.start).trim().is_empty() && from < d.start;
        let conditional = matches!(d.kind, DirectiveKind::If | DirectiveKind::Elif | DirectiveKind::Else | DirectiveKind::Endif);
        if blank && conditional {
            directives.push(from..d.start);
        }
    }
    for at in directives {
        let edits = vec![Edit { range: at.clone(), text: String::new() }];
        ctx.report_directive_fix(PREPROCESSOR, at, "Conditional directives are not indented", edits);
    }
    // Where tokens and comments start. Other lines are inside of strings and stay as they are.
    let mut movable: Vec<u32> = root.leaves().map(Node::start).chain(ctx.file.comments.iter().map(|c| c.start)).collect();
    movable.sort_unstable();
    let mut state = State::default();
    let mut previous: Option<(u32, Node<'a>)> = None;
    let mut tabbed: Vec<&str> = Vec::new();
    for token in root.leaves() {
        let line = ctx.file.line_col(token.start()).0;
        let start = ctx.file.line_range(line).start;
        let indent = ctx.file.slice(start..token.start());
        let last = previous;
        if !indent.trim_start_matches('\u{feff}').trim().is_empty() || previous.is_some_and(|(_, p)| ctx.file.line_col(p.end()).0 == line) {
            if let Some((_, p)) = &mut previous {
                *p = token;
            }
            continue;
        }
        previous = Some((line, token));
        if tabs || token.text().starts_with('\u{feff}') {
            continue;
        }
        if indent.contains('\t') {
            // Lines indented the same way are reported once.
            if tabbed.contains(&indent) {
                continue;
            }
            tabbed.push(indent);
            let text = " ".repeat(width(indent, step) as usize);
            let edits = vec![Edit { range: start..token.start(), text }];
            ctx.report_fix("TabsAndSpacesMismatch", start..token.start(), "Indent with spaces only", Safety::Safe, edits);
            continue;
        }
        tabbed.clear();
        let actual = indent.trim_start_matches('\u{feff}').len() as u32;
        // Comments on lines of their own come first. A documentation comment stands for its declaration.
        let after = last.map_or(0, |(_, p)| p.end());
        let directive = ctx.file.directives.iter().any(|d| d.start >= after && d.end <= token.start());
        let around = |id: &'static str| if directive && id == SIBLING { PREPROCESSOR } else { id };
        let mut documented = false;
        for c in ctx.file.comments_in(after..token.start()) {
            let (l, column) = ctx.file.line_col(c.start);
            let from = c.start - column;
            if column == 0 && !c.doc || documented && c.doc || !ctx.file.slice(from..c.start).bytes().all(|b| b == b' ') {
                continue;
            }
            documented |= c.doc;
            let Some((id, wanted, wrong)) = check(ctx, &mut state, place(token), l, column, step, last) else { break };
            if wrong && id != CHILD && (c.doc || column < wanted) {
                let edits = vec![Edit { range: from..c.start, text: " ".repeat(wanted as usize) }];
                let at = if column == 0 { c.start..c.start + 1 } else { from..c.start };
                let rule = around(id);
                if rule == OUTDENT {
                    ctx.report(rule, at, OUTDENT_MESSAGE);
                } else {
                    ctx.report_fix(rule, at, MESSAGE, Safety::Safe, edits);
                }
            }
        }
        let position = place(token);
        // The other parts of an expression move along.
        let end = match position {
            Place::Part { group, region: CONTINUATION, .. } => group.1,
            _ => token.end(),
        };
        let Some((id, wanted, wrong)) = check(ctx, &mut state, position, line, actual, step, last) else { continue };
        let at = if actual == 0 { token.start()..token.start() + 1 } else { start..token.start() };
        let misplaced = state.misplaced.take_if(|(end, _)| last.is_some_and(|(_, p)| p.end() >= *end));
        if let Some((_, edits)) = misplaced {
            ctx.report_fix(CONTROL, at, "The block above is not indented like its statement", Safety::Safe, edits);
            continue;
        }
        if !wrong || documented || id == CHILD {
            continue;
        }
        let edits = shift(ctx, &movable, token, end, actual, wanted);
        let continued = last.and_then(|(l, _)| state.lines.get(&l)).is_some_and(|l| l.region == Some(CONTINUATION));
        let block = token.parent().filter(|p| !continued && id == CONTROL && token.is(Kind::LBrace) && p.is(Kind::Block));
        if let Some(block) = block {
            state.misplaced = Some((block.end(), edits));
            continue;
        }
        let rule = around(id);
        if rule == OUTDENT {
            ctx.report(rule, at, OUTDENT_MESSAGE);
        } else {
            ctx.report_fix(rule, at, MESSAGE, Safety::Safe, edits);
        }
    }
}

fn width(indent: &str, step: u32) -> u32 {
    indent.chars().fold(0, |at, c| if c == '\t' { (at / step + 1) * step } else { at + 1 })
}

/// Records a line. Returns the rule for it, the wanted column, and whether it is wrong.
fn check<'a>(
    ctx: &Ctx<'a, '_>,
    state: &mut State,
    place: Place<'a>,
    line: u32,
    actual: u32,
    step: u32,
    last: Option<(u32, Node<'a>)>,
) -> Option<(&'static str, u32, bool)> {
    let line_of = |at: u32| ctx.file.line_col(at).0;
    let columns = |state: &State, at: u32| {
        let line = line_of(at);
        state.lines.get(&line).map_or_else(
            || {
                let text = ctx.file.slice(ctx.file.line_range(line));
                let indent = (text.len() - text.trim_start_matches([' ', '\u{feff}']).len()) as u32;
                [indent, indent]
            },
            |l| match l.group {
                // What follows the end of a construct on its last line belongs to the level around it.
                Some((_, end, _)) if l.region == Some(CONTINUATION) && end <= at => [l.base; 2],
                _ => l.columns,
            },
        )
    };
    // Where a token is, and where it would be if its line was indented as wanted.
    let exactly = |state: &State, at: u32| {
        let [actual, wanted] = columns(state, at);
        let column = ctx.file.line_col(at).1;
        [column, (column + wanted).saturating_sub(actual)]
    };
    let resolve = |state: &State, of: Reference<'a>| match of {
        Reference::Line(at, steps) => {
            let found = columns(state, at);
            (found.map(|c| c + steps * step), found[0])
        }
        Reference::Column(node, steps) => (exactly(state, node.start()).map(|c| c + steps * step), columns(state, node.start())[0]),
        Reference::Root => ([0; 2], 0),
    };
    let above = last.and_then(|(l, _)| state.lines.get(&l));
    let above_wanted = above.map_or(0, |l| l.columns[1]);
    let above_column = above.map(|l| l.columns[0]);
    let closed = above.and_then(|l| l.region);
    let above_group = above.and_then(|l| l.group);
    match place {
        Place::Free => None,
        Place::Level { of, region } => {
            let (mut accepted, _) = resolve(state, of);
            if matches!(of, Reference::Line(at, _) if state.lines.get(&line_of(at)).is_some_and(|l| l.first)) {
                accepted[1] = accepted[0];
            }
            let wrong = !accepted.contains(&actual);
            let continued = closed == Some(CONTINUATION);
            let id = match region {
                Some(SIBLING) => SIBLING,
                Some(CONTROL | DECLARATION) if continued && above_column != Some(actual) => SIZE,
                Some(EXPRESSION) if continued && above_column.is_some_and(|c| actual > c) => SIZE,
                Some(region) => region,
                None => closed.unwrap_or(CONTROL),
            };
            state.lines.insert(line, Line { columns: [actual, actual], region, group: None, first: false, base: actual });
            Some((id, accepted[0], wrong))
        }
        Place::Close { of, region } => {
            let (accepted, base) = resolve(state, of);
            let wrong = !accepted.contains(&actual);
            let raised = region == CONTINUATION && accepted[0] > base && actual != base;
            let id = closed.filter(|c| region != CONTINUATION || *c == EXPRESSION).unwrap_or(if raised { SIZE } else { region });
            let id = if !matches!(id, SIZE | PREPROCESSOR) && ctx.enabled(OUTDENT) && !ctx.enabled(id) { OUTDENT } else { id };
            let ends = (region != CONTINUATION).then_some(region);
            state.lines.insert(line, Line { columns: [actual, accepted[0]], region: ends, group: None, first: false, base: actual });
            Some((id, accepted[0], wrong))
        }
        Place::Part { of, group, region } => {
            let inner = [CONTINUATION, CHILD, SWITCH].into_iter().find(|r| *r == region && group.2 != SECTIONS);
            if let Some(known) = state.groups.get_mut(&group) {
                let (wanted, base) = (known.columns[0], known.base);
                let wrong = !known.columns.contains(&actual);
                if wrong {
                    known.columns.push(actual);
                }
                state.lines.insert(line, Line { columns: [actual, wanted], region: inner, group: Some(group), first: false, base });
                let id = closed.filter(|_| above_group != Some(group)).unwrap_or(SIBLING);
                return Some((id, wanted, wrong));
            }
            let (accepted, base) = resolve(state, of);
            let wrong = !accepted.contains(&actual);
            // Links and operands are measured from their line, everything else from its construct.
            let strict = matches!(of, Reference::Line(..)) && group.2 != LINKS;
            state.groups.insert(group, Parts { base, columns: vec![actual] });
            state.lines.insert(line, Line { columns: [actual, accepted[0]], region: inner, group: Some(group), first: true, base });
            let id = if matches!(of, Reference::Root) {
                SIBLING
            } else if let Some(region) = closed.filter(|_| above_wanted > accepted[1]) {
                region
            } else if actual == base || actual < base && strict {
                region
            } else {
                SIZE
            };
            Some((id, accepted[0], wrong))
        }
    }
}

/// Moves a construct with all of its lines.
fn shift<'a>(ctx: &Ctx<'a, '_>, movable: &[u32], token: Node<'a>, end: u32, actual: u32, wanted: u32) -> Vec<Edit> {
    let mut whole = token;
    while let Some(parent) = whole.parent().filter(|p| p.start() == token.start() && !p.is(Kind::CompilationUnit)) {
        whole = parent;
    }
    if token.is(Kind::LBrace) {
        whole = token.parent().filter(|p| !p.is(Kind::EnumDeclaration)).unwrap_or(token);
    }
    let end = end.max(whole.end());
    let line = ctx.file.line_col(token.start()).0;
    let mut edits = Vec::new();
    for l in line..=ctx.file.line_col(end.saturating_sub(1)).0 {
        let start = ctx.file.line_range(l).start;
        let text = ctx.file.slice(ctx.file.line_range(l));
        let column = (text.len() - text.trim_start_matches(' ').len()) as u32;
        let code = movable.binary_search(&(start + column)).is_ok();
        if l > line && (!code || column < actual || start + column >= whole.end() && column == wanted) {
            continue;
        }
        edits.push(Edit { range: start..start + column, text: " ".repeat((column + wanted - actual) as usize) });
    }
    edits
}

fn brace_region<'a>(node: Node<'a>) -> &'static str {
    let parent = node.parent();
    let owned = |f: &dyn Fn(Node<'a>) -> bool| parent.is_some_and(f);
    match node.kind() {
        Kind::SwitchStatement => SWITCH,
        Kind::Block if owned(&|p| p.is_any(&[Kind::LambdaExpression, Kind::AnonymousMethodExpression])) => EXPRESSION,
        Kind::Block if owned(&|p| p.kind().is_member_declaration() || p.is_any(&[Kind::AccessorDeclaration, Kind::LocalFunctionStatement])) => DECLARATION,
        Kind::Block => CONTROL,
        Kind::DeclarationList if owned(&|p| p.is(Kind::NamespaceDeclaration)) => NAMESPACE,
        Kind::DeclarationList | Kind::EnumDeclaration | Kind::AccessorList => DECLARATION,
        _ => EXPRESSION,
    }
}

/// The construct whose start the braces line up with.
fn brace_owner<'a>(node: Node<'a>) -> u32 {
    let own = [Kind::SwitchStatement, Kind::SwitchExpression, Kind::EnumDeclaration, Kind::AnonymousObjectCreationExpression];
    if node.is_any(&own) { node.start() } else { node.parent().map_or(node.start(), declaration_start) }
}

/// A declarator stands for its whole declaration, whose type may take several lines.
fn declaration_start<'a>(node: Node<'a>) -> u32 {
    let declaration = node.parent().filter(|p| node.is(Kind::VariableDeclarator) && p.first_named().is_some());
    declaration.map_or(node.start(), Node::start)
}

fn has_braces<'a>(node: Node<'a>) -> bool {
    node.is_any(&[
        Kind::Block,
        Kind::DeclarationList,
        Kind::EnumDeclaration,
        Kind::AccessorList,
        Kind::SwitchStatement,
        Kind::SwitchExpression,
        Kind::InitializerExpression,
        Kind::AnonymousObjectCreationExpression,
        Kind::PropertyPatternClause,
    ])
}

fn statement_like<'a>(node: Node<'a>) -> bool {
    node.parent().is_some_and(|p| p.is_any(&[Kind::Block, Kind::SwitchSection, Kind::GlobalStatement])) && node.kind().is_statement()
}

/// Places the first token of a line.
fn place<'a>(token: Node<'a>) -> Place<'a> {
    let Some(parent) = token.parent() else { return Place::Free };
    if token.ancestors().any(|a| a.is(Kind::InterpolatedStringExpression) && a.start() < token.start()) {
        return Place::Free;
    }
    let braced = has_braces(parent);
    let element = parent.is(Kind::InitializerExpression) && parent.parent_kind() == Kind::InitializerExpression;
    if token.is(Kind::LBrace) && braced && !(parent.is(Kind::Block) && statement_like(parent)) && !element {
        return Place::Level { of: owner_level(parent), region: Some(brace_region(parent)) };
    }
    if token.is(Kind::LBracket) && parent.is(Kind::CollectionExpression) && parent.is_single_line() {
        return Place::Free;
    }
    if token.is(Kind::LBracket) && parent.is(Kind::CollectionExpression) {
        let owner = parent.parent().map_or(parent.start(), declaration_start);
        if parent.parent().is_some_and(|p| p.is_any(&[Kind::VariableDeclarator, Kind::AssignmentExpression])) {
            return Place::Level { of: Reference::Line(owner, 0), region: Some(EXPRESSION) };
        }
        return Place::Free;
    }
    if token.is(Kind::RBrace) && braced {
        let open = parent.find(Kind::LBrace).filter(|o| starts_line(*o));
        let of = open.map_or_else(|| owner_level(parent), |o| Reference::Line(o.start(), 0));
        return Place::Close { of, region: brace_region(parent) };
    }
    if token.is_any(&[Kind::RParen, Kind::RBracket]) {
        if parent.is(Kind::CollectionExpression) {
            let open = parent.first_leaf();
            let of = if starts_line(open) { Reference::Line(open.start(), 0) } else { level(parent, 0) };
            return Place::Close { of, region: EXPRESSION };
        }
        return Place::Close { of: level(parent, 0), region: CONTINUATION };
    }
    let opens_clause = parent.is_any(&[Kind::ElseClause, Kind::CatchClause, Kind::FinallyClause]) && parent.start() == token.start();
    if opens_clause {
        return parent.parent().map_or(Place::Free, |p| Place::Level { of: Reference::Line(p.start(), 0), region: None });
    }
    if token.is(Kind::KwWhile) && parent.is(Kind::DoStatement) {
        return Place::Level { of: Reference::Line(parent.start(), 0), region: None };
    }
    // Up to the construct that the token does not start.
    let mut inner = token;
    let mut outer = parent;
    loop {
        let label = outer.is(Kind::LabeledStatement) && inner.kind().is_statement();
        if outer.start() < token.start() && !label || outer.is(Kind::CompilationUnit) {
            break;
        }
        inner = outer;
        let Some(next) = outer.parent() else { return Place::Free };
        outer = next;
    }
    let key = |n: Node<'a>, kind: u8| (n.start(), n.end(), kind);
    match outer.kind() {
        Kind::CompilationUnit | Kind::FileScopedNamespaceDeclaration => {
            return Place::Part { of: Reference::Root, group: (0, 0, 0), region: SIBLING };
        }
        Kind::GlobalStatement => return Place::Free,
        Kind::SwitchSection => {
            if inner.is_any(&[Kind::CaseLabel, Kind::DefaultLabel]) || inner.start() == outer.start() {
                let Some(switch) = outer.parent() else { return Place::Free };
                return section(switch);
            }
            if inner.is(Kind::Block) {
                return Place::Free;
            }
            return Place::Part { of: Reference::Line(outer.start(), 1), group: key(outer, 1), region: SWITCH };
        }
        Kind::SwitchStatement if inner.is(Kind::SwitchSection) => return section(outer),
        _ => {}
    }
    if has_braces(outer) && outer.find(Kind::LBrace).is_some_and(|b| b.end() <= token.start()) {
        let open = outer.find(Kind::LBrace).filter(|o| starts_line(*o));
        let of = open.map_or_else(|| deeper(owner_level(outer)), |o| Reference::Line(o.start(), 1));
        return Place::Part { of, group: key(outer, 1), region: brace_region(outer) };
    }
    if inner.kind().is_statement() && outer.kind().is_statement() || outer.is(Kind::ElseClause) {
        let stacked = [Kind::UsingStatement, Kind::ForeachStatement, Kind::FixedStatement, Kind::LockStatement, Kind::ForStatement, Kind::WhileStatement];
        if inner.is_any(&stacked) && inner.kind() == outer.kind() {
            return Place::Level { of: Reference::Line(outer.start(), 0), region: Some(SIBLING) };
        }
        return Place::Part { of: Reference::Line(outer.start(), 1), group: key(outer, 1), region: CHILD };
    }
    if outer.is_any(&[Kind::CollectionExpression, Kind::QueryExpression, Kind::QueryContinuation]) {
        return listed(outer);
    }
    if token.prev_leaf().is_some_and(|p| p.is(Kind::RBracket) && p.parent_kind() == Kind::AttributeList) {
        return Place::Level { of: Reference::Line(outer.start(), 0), region: Some(SIBLING) };
    }
    let header = control_header(outer, token);
    if let Some(first) = header {
        return Place::Part { of: first, group: key(outer, 2), region: CONTINUATION };
    }
    if is_aligned(outer) {
        let mut top = outer;
        while let Some(up) = top.parent().filter(|p| is_aligned(*p)) {
            top = up;
        }
        // `a ?? b ?? c` is nested to the right.
        if top.start() == outer.start() || operator_of(outer) == Some(Kind::QuestionQuestion) {
            if starts_line(outer.first_leaf()) {
                // The first operand has a line of its own; the others follow it.
                return Place::Level { of: Reference::Line(outer.start(), 0), region: Some(SIBLING) };
            }
            // `a || b` is followed by `|| c` below its first operator.
            let (mut first, mut operands) = (outer, 2);
            while let Some(left) = first.first_named().filter(|l| is_aligned(*l) && operator_of(*l) == operator_of(top)) {
                operands += 1;
                first = left;
            }
            let operator = first
                .first_named()
                .and_then(|l| l.last_leaf().next_leaf())
                .filter(|o| operands == 3 && outer.named().all(|n| n.start() != token.start()) && *o != token && !starts_line(*o));
            let of = Reference::Column(operator.unwrap_or(outer.first_leaf()), 0);
            return Place::Part { of, group: key(top, 3), region: CONTINUATION };
        }
    }
    let pattern = chain_top(outer);
    let operand = outer.named().any(|n| n.start() == token.start());
    if outer.is_any(&[Kind::AndPattern, Kind::OrPattern]) && operand && starts_line(pattern.first_leaf()) {
        return Place::Level { of: Reference::Line(pattern.start(), 0), region: Some(SIBLING) };
    }
    if outer.is_any(&[Kind::AndPattern, Kind::OrPattern]) && matches!(level(outer, 1), Reference::Column(..)) {
        return Place::Free;
    }
    if token.is(Kind::Colon)
        && outer.is(Kind::ConditionalExpression)
        && starts_line(outer.first_leaf())
        && outer.find(Kind::Question).is_some_and(|q| !starts_line(q))
    {
        return Place::Free;
    }
    let operates = |n: Node<'a>| is_aligned(n) || n.is(Kind::ConditionalExpression);
    let mut whole = outer;
    while let Some(up) = whole.parent().filter(|p| is_aligned(whole) && is_aligned(*p) && p.start() == whole.start()) {
        whole = up;
    }
    if let Some(up) = whole.parent().filter(|p| operates(outer) && operates(*p)) {
        // `a || b && c`, broken before `b`: the operators below stay on that level. So does the `:` of
        // `: b ? c`, when its `?` does not start a line.
        let before = outer.first_leaf().prev_leaf().filter(|p| starts_line(*p) || starts_line(outer.first_leaf()) && p.parent() == Some(up));
        let same = is_aligned(outer) && is_aligned(up)
            || token.is(Kind::Colon) && up.is(Kind::ConditionalExpression) && outer.find(Kind::Question).is_some_and(|q| !starts_line(q));
        if same && before.is_some_and(|b| b.parent() == Some(up)) {
            return Place::Level { of: Reference::Line(outer.start(), 0), region: Some(SIBLING) };
        }
    }
    let chain = chain_top(outer);
    // The links of a chain share one level.
    let of = level(if outer.is(Kind::MemberAccessExpression) { chain } else { outer }, 1);
    // Layouts of bodies in calls that are closed on a line of their own differ.
    if outer.is(Kind::LambdaExpression) && !matches!(of, Reference::Line(_, 1)) {
        return Place::Free;
    }
    Place::Part { of, group: key(chain, if outer.is_any(&[Kind::MemberAccessExpression, Kind::BaseList]) { LINKS } else { 4 }), region: CONTINUATION }
}

fn section<'a>(switch: Node<'a>) -> Place<'a> {
    let open = switch.find(Kind::LBrace).filter(|o| starts_line(*o));
    let of = open.map_or(switch.start(), Node::start);
    Place::Part { of: Reference::Line(of, 1), group: (switch.start(), switch.end(), SECTIONS), region: SWITCH }
}

/// `[1, 2]` and the clauses of a query.
fn listed<'a>(outer: Node<'a>) -> Place<'a> {
    let query = outer.ancestors().take_while(|a| a.is_any(&[Kind::QueryExpression, Kind::QueryContinuation])).last().unwrap_or(outer);
    let query = if outer.is(Kind::CollectionExpression) { outer } else { query };
    if query.is(Kind::CollectionExpression) {
        return Place::Part { of: level(query, 1), group: (query.start(), query.end(), 5), region: EXPRESSION };
    }
    if starts_line(query.first_leaf()) {
        return Place::Level { of: Reference::Line(query.start(), 0), region: Some(SIBLING) };
    }
    Place::Part { of: level(query, 1), group: (query.start(), query.end(), 5), region: CONTINUATION }
}

/// Whether two tokens are on different lines.
fn apart<'a>(a: Node<'a>, b: Node<'a>) -> bool {
    b.file().slice(a.end()..b.start()).contains('\n')
}

fn starts_line<'a>(token: Node<'a>) -> bool {
    token.prev_leaf().is_none_or(|p| p.end() > token.start() || apart(p, token))
}

/// Operators whose operands are lined up. Comparisons for equality are not.
fn is_aligned<'a>(node: Node<'a>) -> bool {
    node.is(Kind::BinaryExpression) && node.find(Kind::KwIs).is_none() && node.find(Kind::KwAs).is_none()
}

fn operator_of<'a>(binary: Node<'a>) -> Option<Kind> {
    binary.first_named().and_then(|l| l.last_leaf().next_leaf()).map(Node::kind)
}

/// `a.B().C()`: all links of a chain are lined up.
fn chain_top<'a>(node: Node<'a>) -> Node<'a> {
    let links = [Kind::MemberAccessExpression, Kind::InvocationExpression, Kind::ElementAccessExpression, Kind::ConditionalAccessExpression];
    let mut top = node;
    let patterns = [Kind::AndPattern, Kind::OrPattern];
    while let Some(up) = top.parent().filter(|p| top.is_any(&patterns) && p.is_any(&patterns)) {
        top = up;
    }
    if node.is_any(&links) {
        while let Some(up) = top.parent().filter(|p| p.is_any(&links) && p.start() == node.start()) {
            top = up;
        }
    }
    top
}

fn header_paren<'a>(statement: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    let headed = [
        Kind::IfStatement,
        Kind::WhileStatement,
        Kind::ForStatement,
        Kind::ForeachStatement,
        Kind::SwitchStatement,
        Kind::LockStatement,
        Kind::UsingStatement,
        Kind::FixedStatement,
    ];
    if !statement.is_any(&headed) {
        return None;
    }
    let open = statement.find(Kind::LParen)?;
    let close = statement.find_all(Kind::RParen).last()?;
    Some((open, close))
}

/// For a token directly in `for (…)` and the like: where its line should start.
fn control_header<'a>(outer: Node<'a>, token: Node<'a>) -> Option<Reference<'a>> {
    let (open, close) = header_paren(outer)?;
    if token.start() <= open.start() || token.start() >= close.start() {
        return None;
    }
    let first = open.next_leaf()?;
    Some(if starts_line(first) { Reference::Line(outer.start(), 1) } else { Reference::Column(first, 0) })
}

/// The level of an expression, some steps deeper: that of its line, plus what the constructs around it add
/// that start on the same line and go on below.
fn level<'a>(node: Node<'a>, steps: u32) -> Reference<'a> {
    let start = node.first_leaf();
    let line = start.line();
    let mut steps = steps;
    let mut chained = false;
    let mut below = node;
    for a in node.ancestors() {
        if a.kind().is_member_declaration() || has_braces(a) {
            break;
        }
        if let Some((open, close)) = header_paren(a) {
            let first = open.next_leaf().unwrap_or(open);
            let inside = start.start() > open.start() && start.start() < close.start();
            if inside && !starts_line(first) && !apart(open, start) {
                return Reference::Column(first, steps);
            }
        }
        if a.kind().is_statement() || a.line() != line {
            break;
        }
        // `F(x => {` … `}` and `)` on a line of its own.
        let wrapped = a.is(Kind::ArgumentList) && a.last_leaf().is(Kind::RParen) && starts_line(a.last_leaf());
        if wrapped && a.first_leaf().next_leaf().is_some_and(|f| !starts_line(f)) {
            steps += 1;
        }
        // `a.F(…)` with `.G()` below.
        let links = a.is(Kind::MemberAccessExpression) && a.first_named() == Some(below);
        if links && a.find(Kind::Dot).is_some_and(starts_line) {
            steps += u32::from(!chained);
            chained = true;
        }
        // `a + b(…)` with `+ c` below.
        let left = is_aligned(a) && a.first_named() == Some(below) && !starts_line(a.first_leaf());
        let operator = left.then(|| below.last_leaf().next_leaf()).flatten();
        if operator.is_some_and(|o| starts_line(o) || o.next_leaf().is_some_and(starts_line)) {
            return Reference::Column(a.first_leaf(), steps);
        }
        below = a;
    }
    Reference::Line(node.start(), steps)
}

fn deeper<'a>(of: Reference<'a>) -> Reference<'a> {
    match of {
        Reference::Line(at, steps) => Reference::Line(at, steps + 1),
        Reference::Column(node, steps) => Reference::Column(node, steps + 1),
        Reference::Root => Reference::Root,
    }
}

/// The level of the construct that braces belong to.
fn owner_level<'a>(node: Node<'a>) -> Reference<'a> {
    let start = brace_owner(node);
    let owner = if node.start() == start { Some(node) } else { node.parent() };
    match owner.filter(|o| brace_region(node) == EXPRESSION && o.start() == start) {
        Some(owner) => level(owner, 0),
        None => Reference::Line(start, 0),
    }
}
