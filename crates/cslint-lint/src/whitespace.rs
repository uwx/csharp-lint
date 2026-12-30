//! Whitespace the way `dotnet format` and `IDE0055` want it.
//!
//! Every pair of neighboring tokens either asks for a line break, for a number of spaces or for
//! nothing. A token that starts a line because something asked for it gets the indentation of the block
//! it is in. Any other token that starts a line moves along with the construct it belongs to.
use crate::syntax::{Comment, DirectiveKind, Field, Kind, Node, SourceFile};
use std::ops::Range;

/// The formatting options of `.editorconfig`, with the defaults of the SDK.
#[derive(Clone, Debug)]
pub struct Style {
    pub step: i32,
    pub tab: i32,
    pub tabs: bool,
    /// Kinds of constructs whose brace starts a line.
    pub braces: Braces,
    pub before_else: bool,
    pub before_catch: bool,
    pub before_finally: bool,
    pub initializer_members: bool,
    pub anonymous_members: bool,
    pub query_clauses: bool,
    pub indent_contents: bool,
    pub indent_braces: bool,
    pub indent_case: bool,
    pub indent_case_block: bool,
    pub indent_switch: bool,
    pub labels: Labels,
    pub after_cast: bool,
    pub after_keyword: bool,
    pub in_control_parens: bool,
    pub in_expression_parens: bool,
    pub in_cast_parens: bool,
    pub before_base_colon: bool,
    pub after_base_colon: bool,
    pub binary: Binary,
    pub in_parameters: bool,
    pub in_empty_parameters: bool,
    pub before_parameters: bool,
    pub in_arguments: bool,
    pub in_empty_arguments: bool,
    pub before_arguments: bool,
    pub after_comma: bool,
    pub before_comma: bool,
    pub after_dot: bool,
    pub before_dot: bool,
    pub after_for_semicolon: bool,
    pub before_for_semicolon: bool,
    pub ignore_declarations: bool,
    pub before_square: bool,
    pub in_empty_square: bool,
    pub in_square: bool,
    pub keep_statements: bool,
    pub keep_blocks: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Labels {
    Left,
    OneLess,
    Same,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Binary {
    Spaces,
    None,
    Ignore,
}

/// Names from `csharp_new_line_before_open_brace`.
const BRACES: [&str; 9] = [
    "accessors",
    "anonymous_methods",
    "anonymous_types",
    "control_blocks",
    "lambdas",
    "methods",
    "object_collection_array_initializers",
    "properties",
    "types",
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Braces(u16);

impl Braces {
    fn parse(value: &str) -> Braces {
        let bit = |name: &str| BRACES.iter().position(|b| *b == name).map_or(0, |i| 1 << i);
        Braces(match value {
            "all" => u16::MAX,
            list => list.split(',').map(|n| bit(n.trim())).fold(0, |a, b| a | b),
        })
    }

    fn has(self, name: &str) -> bool {
        BRACES.iter().position(|b| *b == name).is_some_and(|i| self.0 & (1 << i) != 0)
    }
}

impl Style {
    pub fn read<'a>(option: impl Fn(&str) -> Option<&'a str>) -> Style {
        let flag = |key: &str, default: bool| option(key).map_or(default, |v| v.trim().eq_ignore_ascii_case("true"));
        let number = |key: &str| option(key).and_then(|v| v.trim().parse::<i32>().ok()).filter(|n| *n > 0);
        let parens = option("csharp_space_between_parentheses").unwrap_or("");
        let within = |name: &str| parens.split(',').any(|p| p.trim() == name);
        let step = number("indent_size");
        let tab = number("tab_width").or(step).unwrap_or(4);
        Style {
            step: step.unwrap_or(tab),
            tab,
            tabs: option("indent_style").is_some_and(|v| v == "tab"),
            braces: Braces::parse(option("csharp_new_line_before_open_brace").unwrap_or("all")),
            before_else: flag("csharp_new_line_before_else", true),
            before_catch: flag("csharp_new_line_before_catch", true),
            before_finally: flag("csharp_new_line_before_finally", true),
            initializer_members: flag("csharp_new_line_before_members_in_object_initializers", true),
            anonymous_members: flag("csharp_new_line_before_members_in_anonymous_types", true),
            query_clauses: flag("csharp_new_line_between_query_expression_clauses", true),
            indent_contents: flag("csharp_indent_block_contents", true),
            indent_braces: flag("csharp_indent_braces", false),
            indent_case: flag("csharp_indent_case_contents", true),
            indent_case_block: flag("csharp_indent_case_contents_when_block", true),
            indent_switch: flag("csharp_indent_switch_labels", true),
            labels: match option("csharp_indent_labels") {
                Some("flush_left") => Labels::Left,
                Some("no_change") => Labels::Same,
                _ => Labels::OneLess,
            },
            after_cast: flag("csharp_space_after_cast", false),
            after_keyword: flag("csharp_space_after_keywords_in_control_flow_statements", true),
            in_control_parens: within("control_flow_statements"),
            in_expression_parens: within("expressions"),
            in_cast_parens: within("type_casts"),
            before_base_colon: flag("csharp_space_before_colon_in_inheritance_clause", true),
            after_base_colon: flag("csharp_space_after_colon_in_inheritance_clause", true),
            binary: match option("csharp_space_around_binary_operators") {
                Some("none") => Binary::None,
                Some("ignore") => Binary::Ignore,
                _ => Binary::Spaces,
            },
            in_parameters: flag("csharp_space_between_method_declaration_parameter_list_parentheses", false),
            in_empty_parameters: flag("csharp_space_between_method_declaration_empty_parameter_list_parentheses", false),
            before_parameters: flag("csharp_space_between_method_declaration_name_and_open_parenthesis", false),
            in_arguments: flag("csharp_space_between_method_call_parameter_list_parentheses", false),
            in_empty_arguments: flag("csharp_space_between_method_call_empty_parameter_list_parentheses", false),
            before_arguments: flag("csharp_space_between_method_call_name_and_opening_parenthesis", false),
            after_comma: flag("csharp_space_after_comma", true),
            before_comma: flag("csharp_space_before_comma", false),
            after_dot: flag("csharp_space_after_dot", false),
            before_dot: flag("csharp_space_before_dot", false),
            after_for_semicolon: flag("csharp_space_after_semicolon_in_for_statement", true),
            before_for_semicolon: flag("csharp_space_before_semicolon_in_for_statement", false),
            ignore_declarations: option("csharp_space_around_declaration_statements") == Some("ignore"),
            before_square: flag("csharp_space_before_open_square_brackets", false),
            in_empty_square: flag("csharp_space_between_empty_square_brackets", false),
            in_square: flag("csharp_space_between_square_brackets", false),
            keep_statements: flag("csharp_preserve_single_line_statements", true),
            keep_blocks: flag("csharp_preserve_single_line_blocks", true),
        }
    }

    fn indentation(&self, columns: i32) -> String {
        let columns = columns.max(0);
        if self.tabs { "\t".repeat((columns / self.tab) as usize) + &spaces(columns % self.tab) } else { spaces(columns) }
    }

    fn advance(&self, mut column: i32, text: &str) -> i32 {
        let last = text.rsplit('\n').next().unwrap_or(text);
        if last.len() != text.len() {
            column = 0;
        }
        for c in last.chars() {
            match c {
                '\t' => column = column / self.tab * self.tab + self.tab,
                '\u{feff}' | '\r' => {}
                c => column += c.len_utf16() as i32,
            }
        }
        column
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Line {
    /// A break belongs here, unless the construct is short enough to share a line.
    Break,
    /// A break is up to the author, but sets the indentation if there is one.
    Keep,
    /// What follows belongs on the same line.
    Join,
}

/// How the whitespace in a file has to change.
pub fn changes<'a>(file: &'a SourceFile, style: &Style) -> Vec<(Range<u32>, String)> {
    let tokens: Vec<Node<'a>> = file.root().leaves().filter(|l| l.start() < l.end() || l.is(Kind::Eof)).collect();
    let mut f = Formatter {
        file,
        style,
        newline: file.newline(),
        old: Vec::with_capacity(tokens.len()),
        new: Vec::with_capacity(tokens.len()),
        index: vec![u32::MAX; file.node_count()],
        first: Vec::with_capacity(tokens.len()),
        origin: Vec::with_capacity(tokens.len()),
        tokens,
        out: Vec::new(),
    };
    for (i, t) in f.tokens.iter().enumerate() {
        f.index[t.id() as usize] = i as u32;
    }
    f.run();
    let off = switched_off(file, &f.tokens);
    f.out.retain(|(r, _)| !off.iter().any(|o| o.start < r.end && r.start < o.end));
    // Whole lines that stay are no part of a change.
    trim(file, &mut f.out, true);
    f.out = joined(file, f.out);
    trim(file, &mut f.out, false);
    f.out
}

/// Moves the start of each change to where old and new text differ, or to the start of that line.
fn trim(file: &SourceFile, changes: &mut [(Range<u32>, String)], lines: bool) {
    for (range, text) in changes {
        let old = &file.text[range.start as usize..range.end as usize];
        let mut same = old.bytes().zip(text.bytes()).take_while(|(a, b)| a == b).count();
        if lines {
            same = old[..same].rfind('\n').map_or(0, |i| i + 1);
        } else if old[..same].ends_with('\r') {
            same -= 1;
        }
        range.start += same as u32;
        text.drain(..same);
    }
}

/// The lines of a documentation comment count as one change, except for the first.
fn joined(file: &SourceFile, changes: Vec<(Range<u32>, String)>) -> Vec<(Range<u32>, String)> {
    // The line of a `///` comment that the position is in front of.
    let documents = |at: u32| {
        let i = file.comments.partition_point(|c| c.start < at);
        file.comments.get(i).filter(|c| c.start == at && c.doc && !c.block)
    };
    let mut out: Vec<(Range<u32>, String)> = Vec::with_capacity(changes.len());
    // Where the comment goes on, and whether its changes have been joined already.
    let mut run: Option<(u32, bool)> = None;
    for (range, text) in changes {
        let Some(comment) = documents(range.end) else {
            run = None;
            out.push((range, text));
            continue;
        };
        let end = file.line_range(file.line_col(comment.start).0).end;
        let content = file.slice(comment.start..end);
        match (run, out.last_mut()) {
            (Some((next, true)), Some(last)) if range.start == next && last.0.end == next => {
                last.1.push_str(&text);
                last.1.push_str(content);
                last.0.end = end;
                run = Some((end, true));
            }
            (Some((next, false)), _) if range.start == next => {
                out.push((range.start..end, text + content));
                run = Some((end, true));
            }
            _ => {
                out.push((range, text));
                run = Some((end, false));
            }
        }
    }
    out
}

/// What lies between `#pragma warning disable format` and its counterpart.
fn switched_off<'a>(file: &SourceFile, tokens: &[Node<'a>]) -> Vec<Range<u32>> {
    let mut out: Vec<Range<u32>> = Vec::new();
    let mut open = None;
    for d in file.directives.iter().filter(|d| d.kind == DirectiveKind::Pragma && d.active) {
        let mut words = d.argument.split([' ', '\t', ',']).filter(|w| !w.is_empty());
        if words.next() != Some("warning") {
            continue;
        }
        let state = words.next();
        if !words.any(|w| w == "format") {
            continue;
        }
        match state {
            Some("disable") => open = open.or(Some(d.end)),
            // The whitespace around the directive still belongs to the region.
            Some("restore") => out.extend(open.take().map(|from| from..tokens.iter().find(|t| t.start() > d.end).map_or(d.end, |t| t.start()))),
            _ => {}
        }
    }
    out.extend(open.map(|from| from..file.text.len() as u32));
    out
}

struct Formatter<'a> {
    file: &'a SourceFile,
    style: &'a Style,
    newline: &'a str,
    tokens: Vec<Node<'a>>,
    /// Columns before and after formatting, by token.
    old: Vec<i32>,
    new: Vec<i32>,
    index: Vec<u32>,
    /// The first token on the line of each token.
    first: Vec<usize>,
    /// The same before formatting.
    origin: Vec<usize>,
    out: Vec<(Range<u32>, String)>,
}

impl<'a> Formatter<'a> {
    fn run(&mut self) {
        let mut old = 0;
        let mut new = 0;
        for i in 0..self.tokens.len() {
            let t = self.tokens[i];
            let from = if i == 0 { 0 } else { self.tokens[i - 1].end() };
            let gap = from..t.start();
            let text = self.file.slice(gap.clone());
            old = self.style.advance(old, text);
            self.old.push(old);
            let starts = text.contains('\n') || i == 0;
            self.origin.push(if starts { i } else { self.origin[i - 1] });
            let (column, breaks) = self.gap(i, gap, new);
            new = column;
            self.new.push(new);
            let first = if breaks || i == 0 { i } else { self.first[i - 1] };
            self.first.push(first);
            old = self.style.advance(old, t.text());
            // Lines inside of a string stay where they are.
            new = if t.text().contains('\n') { self.style.advance(0, t.text()) } else { self.style.advance(new, t.text()) };
        }
    }

    fn replace(&mut self, range: Range<u32>, text: String) {
        if self.file.slice(range.clone()) != text {
            self.out.push((range, text));
        }
    }

    /// Formats what is between a token and the one before it. Returns the column after it and
    /// whether the token starts a line.
    fn gap(&mut self, i: usize, gap: Range<u32>, column: i32) -> (i32, bool) {
        let text = self.file.slice(gap.clone());
        let b = self.tokens[i];
        let a = i.checked_sub(1).map(|i| self.tokens[i]);
        if b.is(Kind::Eof) && text.trim().is_empty() {
            return self.end(gap, column);
        }
        if a.is_some_and(|a| in_text(a, b)) {
            return (self.style.advance(column, text), text.contains('\n'));
        }
        if !text.trim_start_matches('\u{feff}').trim().is_empty() {
            return self.trivia(i, gap, column);
        }
        let op = match a {
            Some(a) => self.line(a, b),
            None => Some(Line::Keep),
        };
        let lines = text.matches('\n').count();
        if lines > 0 && op == Some(Line::Join) {
            self.replace(gap, " ".to_string());
            return (column + 1, false);
        }
        if lines > 0 || i == 0 {
            let indent = self.indentation(i, op);
            // Separates the types from the declaration of their namespace.
            let alone = lines == 1 && a.is_some_and(|a| a.is(Kind::Semi) && a.parent_kind() == Kind::FileScopedNamespaceDeclaration);
            let extra = if alone { self.newline } else { "" };
            let bom = if text.starts_with('\u{feff}') { "\u{feff}" } else { "" };
            self.replace(gap, format!("{bom}{extra}{}{}", breaks(text), self.style.indentation(indent)));
            return (indent, true);
        }
        let Some(a) = a else { return (column, true) };
        if op == Some(Line::Break) && !self.shares_line(a, b) {
            let indent = self.base(b, i);
            self.replace(gap, format!("{}{}", self.newline, self.style.indentation(indent)));
            return (indent, true);
        }
        let width = if in_table(b) { None } else { space(self.style, a, b) };
        match width {
            Some(n) => {
                self.replace(gap, spaces(n));
                (column + n, false)
            }
            None => (self.style.advance(column, text), false),
        }
    }

    fn end(&mut self, gap: Range<u32>, column: i32) -> (i32, bool) {
        let text = self.file.slice(gap.clone());
        let lines = text.matches('\n').count();
        self.replace(gap, breaks(text));
        (if lines > 0 { 0 } else { column }, lines > 0)
    }

    /// The column of a token that starts a line.
    fn indentation(&self, i: usize, op: Option<Line>) -> i32 {
        let t = self.tokens[i];
        // The parts of an array stay where they are, except for the brace that opens it.
        let part = |p: Node<'a>| is_array(p) && !p.is_single_line() && !(t.is(Kind::LBrace) && t.parent() == Some(p));
        if t.ancestors().any(part) {
            return self.old[i];
        }
        if op.is_some() {
            return self.base(t, i);
        }
        let moved = self.moved(t);
        (self.old[i] + moved).max(0)
    }

    fn position(&self, node: Node<'a>) -> usize {
        self.index[node.first_leaf().id() as usize] as usize
    }

    /// How far the line that the construct around a token starts on has moved.
    fn moved(&self, t: Node<'a>) -> i32 {
        self.anchor(t).map_or(0, |a| {
            let line = self.origin[a];
            self.new[line] - self.old[line]
        })
    }

    /// The token whose movement the parts of a construct follow.
    fn anchor(&self, t: Node<'a>) -> Option<usize> {
        for p in t.ancestors() {
            let k = p.kind();
            let first = match k {
                Kind::Block => match p.parent().filter(|b| !b.is(Kind::Block)) {
                    Some(owner) => owner.first_leaf(),
                    None => p.first_leaf(),
                },
                _ if k.is_statement() || k.is_lambda() || k.is_type_declaration() || k.is_member_declaration() => p.first_leaf(),
                Kind::AccessorDeclaration | Kind::UsingDirective | Kind::NamespaceDeclaration | Kind::FileScopedNamespaceDeclaration => p.first_leaf(),
                _ => continue,
            };
            if first.start() < t.start() {
                return Some(self.index[first.id() as usize] as usize);
            }
        }
        None
    }

    /// The indentation of the block that a token is in.
    fn base(&self, t: Node<'a>, i: usize) -> i32 {
        let mut child = t;
        let mut steps = 0;
        while let Some(p) = child.parent() {
            if let Some((relative, n)) = self.step(p, child, t) {
                steps += n;
                if let Some(to) = relative {
                    let at = self.position(to);
                    if at < i {
                        return (self.new[self.first[at]] + steps * self.style.step).max(0);
                    }
                }
            }
            child = p;
        }
        (steps * self.style.step).max(0)
    }

    /// How much deeper the child of a node is, and the construct to count from.
    fn step(&self, p: Node<'a>, child: Node<'a>, t: Node<'a>) -> Option<(Option<Node<'a>>, i32)> {
        let brace = child.is_any(&[Kind::LBrace, Kind::RBrace]) && child == t;
        let style = self.style;
        let inside = i32::from(if brace { style.indent_braces } else { style.indent_contents });
        let inner = i32::from(!brace || style.indent_braces);
        let braced = || p.children().any(|c| c.is(Kind::LBrace) && c.start() <= child.start());
        match p.kind() {
            Kind::Block => match p.parent().filter(|o| o.kind().is_lambda()) {
                Some(_) => Some((opening(p), i32::from(!brace))),
                None => Some((None, inside)),
            },
            Kind::DeclarationList | Kind::AccessorList => Some((None, inner)),
            Kind::SwitchStatement if braced() => Some((None, i32::from(if brace { style.indent_braces } else { style.indent_switch }))),
            Kind::EnumDeclaration if braced() => Some((None, inner)),
            Kind::SwitchSection if !child.is_any(&[Kind::CaseLabel, Kind::DefaultLabel]) => {
                Some((None, i32::from(if child.is(Kind::Block) { style.indent_case_block } else { style.indent_case })))
            }
            Kind::LabeledStatement if child.is(Kind::Identifier) => match style.labels {
                Labels::OneLess => Some((None, -1)),
                Labels::Left => Some((None, -1000)),
                Labels::Same => None,
            },
            Kind::InitializerExpression | Kind::AnonymousObjectCreationExpression if braced() => {
                let owner = p.parent().filter(|o| {
                    p.is(Kind::InitializerExpression)
                        && o.is_any(&[
                            Kind::ObjectCreationExpression,
                            Kind::ImplicitObjectCreationExpression,
                            Kind::ArrayCreationExpression,
                            Kind::ImplicitArrayCreationExpression,
                            Kind::StackallocExpression,
                            Kind::AssignmentExpression,
                        ])
                });
                let relative = if p.parent_kind() == Kind::WithExpression { opening(p) } else { owner.or(Some(p)) };
                Some((relative, inner))
            }
            Kind::SwitchExpression if braced() => Some((Some(p), inner + i32::from(!brace && style.indent_braces))),
            Kind::PropertyPatternClause => Some((opening(p), inner)),
            Kind::IfStatement | Kind::WhileStatement | Kind::ForStatement | Kind::ForeachStatement | Kind::DoStatement | Kind::ElseClause
                if embedded(p, child) =>
            {
                Some((None, 1))
            }
            Kind::UsingStatement | Kind::LockStatement | Kind::FixedStatement if embedded(p, child) && !child.is(p.kind()) => Some((None, 1)),
            _ => None,
        }
    }

    /// What two tokens say about the line break between them.
    fn line(&self, a: Node<'a>, b: Node<'a>) -> Option<Line> {
        use Line::{Break, Join, Keep};
        let (pa, pb) = (a.parent_kind(), b.parent_kind());
        let list = |n: Node<'a>| n.parent().is_some_and(is_array);
        if b.is(Kind::LBrace) {
            // Blocks inside of expressions stay where they are once they have their own line.
            let inner =
                pb == Kind::PropertyPatternClause || b.parent().and_then(Node::parent).is_some_and(|o| o.kind().is_lambda() || o.is(Kind::WithExpression));
            if !in_table(b) && !brace_option(b).is_none_or(|name| self.style.braces.has(name)) {
                return Some(Join);
            }
            return if list(b) || inner && self.file.slice(a.end()..b.start()).contains('\n') { None } else { Some(Break) };
        }
        if b.is(Kind::RBrace) {
            return if list(b) { None } else { Some(Break) };
        }
        let continues = match b.kind() {
            Kind::KwElse => Some(self.style.before_else),
            Kind::KwCatch => Some(self.style.before_catch),
            Kind::KwFinally => Some(self.style.before_finally),
            _ => None,
        };
        if let Some(apart) = continues {
            return Some(if apart || !a.is(Kind::RBrace) { Break } else { Join });
        }
        if b.is(Kind::KwWhile) && pb == Kind::DoStatement {
            return Some(if a.is(Kind::RBrace) { Keep } else { Break });
        }
        let members = |n: Node<'a>| match n.parent_kind() {
            Kind::InitializerExpression => self.style.initializer_members,
            Kind::AnonymousObjectCreationExpression => self.style.anonymous_members,
            _ => true,
        };
        if a.is(Kind::LBrace) {
            return if list(a) { None } else { Some(Break) };
        }
        if a.is(Kind::RBrace) {
            let joined = b.is_any(&[Kind::Semi, Kind::Comma, Kind::RParen, Kind::RBracket, Kind::Dot, Kind::Question, Kind::Colon, Kind::Eq, Kind::Bang])
                || pa == Kind::PropertyPatternClause
                || pa.is_expression();
            return if joined { None } else { Some(Break) };
        }
        if a.is(Kind::Comma) && list(a) {
            return None;
        }
        if a.is(Kind::Comma) {
            if pa == Kind::DeclarationList {
                return Some(Keep);
            }
            return matches!(pa, Kind::InitializerExpression | Kind::AnonymousObjectCreationExpression | Kind::SwitchExpression).then_some(if members(a) {
                Break
            } else {
                Keep
            });
        }
        if a.is(Kind::Colon) {
            return matches!(pa, Kind::CaseLabel | Kind::DefaultLabel | Kind::LabeledStatement).then_some(if self.style.keep_statements {
                Keep
            } else {
                Break
            });
        }
        if a.is(Kind::Semi) {
            return (pa != Kind::ForStatement).then_some(if pa == Kind::UsingDirective || !self.style.keep_statements && pa.is_statement() {
                Break
            } else {
                Keep
            });
        }
        if a.is(Kind::RBracket) && pa == Kind::AttributeList {
            let owner = a.parent().and_then(Node::parent).map_or(Kind::Error, Node::kind);
            return (!matches!(owner, Kind::Parameter | Kind::TypeParameter | Kind::LambdaExpression)).then_some(if owner == Kind::AccessorDeclaration {
                Break
            } else {
                Keep
            });
        }
        // The body of `if` and the like.
        let head = b.ancestors().take_while(|n| n.start() == b.start()).find(|n| n.parent().is_some_and(|p| embedded(p, *n)));
        if head.is_some() {
            return Some(if self.style.keep_statements { Keep } else { Break });
        }
        None
    }

    /// A construct that fits one line may stay on it.
    fn shares_line(&self, a: Node<'a>, b: Node<'a>) -> bool {
        let body = b.parent().is_some_and(|p| {
            p.is_any(&[Kind::Block, Kind::AccessorList, Kind::PropertyPatternClause])
                && p.is_single_line()
                && (self.style.keep_statements || p.named().count() < 2)
        });
        if a.is(Kind::RBracket) && a.parent_kind() == Kind::AttributeList {
            return false;
        }
        let accessors = b.ancestors().find(|p| p.is(Kind::AccessorList)).is_some_and(|l| {
            let property = l.parent().unwrap_or(l);
            l.is_single_line() && property.child(Field::Value).is_some() && self.fits(property, property)
        });
        let pattern = [a, b].iter().any(|n| n.parent_kind() == Kind::PropertyPatternClause && n.parent().is_some_and(Node::is_single_line));
        if in_table(b) || accessors || pattern || self.style.keep_blocks && b.is(Kind::LBrace) && body {
            return true;
        }
        b.ancestors().any(|p| {
            let k = p.kind();
            if p.start() > a.start() {
                return false;
            }
            let whole = matches!(k, Kind::Block | Kind::AccessorList | Kind::DeclarationList | Kind::InitializerExpression | Kind::SwitchExpression)
                || matches!(k, Kind::PropertyPatternClause | Kind::AnonymousObjectCreationExpression | Kind::AccessorDeclaration)
                || k.is_statement()
                || k.is_lambda()
                || k.is_expression()
                || k.is_member_declaration()
                || k.is_type_declaration();
            let kept = match k {
                Kind::Block | Kind::AccessorList | Kind::DeclarationList | Kind::AccessorDeclaration => self.style.keep_blocks,
                _ if k.is_statement() => self.style.keep_statements,
                _ if k.is_expression() || matches!(k, Kind::InitializerExpression | Kind::PropertyPatternClause) => true,
                _ => self.style.keep_blocks,
            };
            whole && kept && self.fits(p, b)
        })
    }

    /// Whether a construct is on one line, not counting its attributes. What follows the braces does not matter to them.
    fn fits(&self, p: Node<'a>, b: Node<'a>) -> bool {
        let start = p.children().find(|c| !c.is(Kind::AttributeList)).map_or(p.start(), Node::start);
        let end = if b.is(Kind::LBrace) && !p.is(Kind::Block) { b.parent().map_or(p.end(), |o| if o == p { p.end() } else { o.end() }) } else { p.end() };
        start <= b.start() && !self.file.slice(start..end).contains('\n')
    }

    /// Comments and directives between two tokens.
    fn trivia(&mut self, i: usize, gap: Range<u32>, column: i32) -> (i32, bool) {
        let b = self.tokens[i];
        let a = i.checked_sub(1).map(|i| self.tokens[i]);
        let op = match a {
            Some(a) => self.line(a, b),
            None => Some(Line::Keep),
        };
        let mut items: Vec<(Range<u32>, bool)> = self.file.comments_in(gap.clone()).map(|c: &Comment| (c.start..c.end, false)).collect();
        let from = self.file.directives.partition_point(|d| d.start < gap.start);
        for d in self.file.directives[from..].iter().take_while(|d| d.start < gap.end) {
            items.push((d.start..d.end, !matches!(d.kind, DirectiveKind::Region | DirectiveKind::Endregion)));
        }
        items.extend(self.file.inactive.iter().filter(|r| r.start >= gap.start && r.end <= gap.end && r.start < r.end).map(|r| (r.clone(), true)));
        items.sort_by_key(|i| i.0.start);
        let mut at = gap.start;
        let mut column = column;
        let mut fresh = i == 0;
        // Comments below one that ends a line of code are lined up with it.
        let mut trailing = None;
        for (range, fixed) in items {
            if range.start < at {
                continue;
            }
            let text = self.file.slice(at..range.start);
            let lines = text.matches('\n').count();
            let inactive = self.file.inactive.contains(&range);
            if inactive {
                at = range.end;
                fresh = true;
                continue;
            }
            if lines > 0 || fresh {
                let indent = if fixed {
                    0
                } else {
                    trailing
                        .filter(|_| op.is_none() && lines == 1 && !self.file.slice(range.clone()).starts_with("///"))
                        .unwrap_or_else(|| self.comment_indentation(i, op, range.start))
                };
                let bom = if text.starts_with('\u{feff}') { "\u{feff}" } else { "" };
                self.replace(at..range.start, format!("{bom}{}{}", breaks(text), self.style.indentation(indent)));
                column = indent;
            } else {
                column = self.style.advance(column, text);
                trailing = self.file.slice(range.clone()).starts_with("//").then_some(column);
            }
            column = self.style.advance(column, self.file.slice(range.clone()));
            at = range.end;
            fresh = false;
        }
        let text = self.file.slice(at..gap.end);
        let lines = text.matches('\n').count();
        if b.is(Kind::Eof) {
            self.replace(at..gap.end, breaks(text));
            return (0, true);
        }
        if lines > 0 || fresh {
            let indent = self.indentation(i, op);
            if op.is_none() && in_table(b) && indent == self.old[i] {
                return (indent, true);
            }
            self.replace(at..gap.end, format!("{}{}", breaks(text), self.style.indentation(indent)));
            return (indent, true);
        }
        let width = if text.contains('\t') { 1 } else { text.len() as i32 };
        self.replace(at..gap.end, spaces(width));
        (column + width, false)
    }

    fn comment_indentation(&self, i: usize, op: Option<Line>, start: u32) -> i32 {
        let t = self.tokens[i];
        if t.is(Kind::Eof) {
            return 0;
        }
        if op.is_none() {
            let old = self.style.advance(0, self.file.slice(self.file.line_range(self.file.line_col(start).0).start..start));
            return (old + self.moved(t)).max(0);
        }
        let base = self.base(t, i);
        let label = t.is(Kind::Identifier) && t.parent_kind() == Kind::LabeledStatement;
        if t.is(Kind::RBrace) {
            let deeper = i32::from(self.style.indent_contents || t.parent_kind() != Kind::Block) - i32::from(self.style.indent_braces);
            return base + deeper * self.style.step;
        }
        if label { base + self.style.step } else { base }
    }
}

/// The entry of `csharp_new_line_before_open_brace` that a brace falls under.
fn brace_option<'a>(brace: Node<'a>) -> Option<&'static str> {
    let owner = brace.parent()?;
    let around = owner.parent_kind();
    Some(match owner.kind() {
        Kind::DeclarationList | Kind::EnumDeclaration => "types",
        Kind::AccessorList => "properties",
        Kind::SwitchStatement => "control_blocks",
        Kind::InitializerExpression | Kind::SwitchExpression => "object_collection_array_initializers",
        Kind::AnonymousObjectCreationExpression => "anonymous_types",
        Kind::Block => match around {
            Kind::AccessorDeclaration => "accessors",
            Kind::LambdaExpression => "lambdas",
            Kind::AnonymousMethodExpression => "anonymous_methods",
            Kind::LocalFunctionStatement => "methods",
            Kind::Block | Kind::GlobalStatement | Kind::LabeledStatement => return None,
            k if k.is_member_declaration() => "methods",
            _ => "control_blocks",
        },
        _ => return None,
    })
}

fn opening<'a>(braces: Node<'a>) -> Option<Node<'a>> {
    braces.find(Kind::LBrace)
}

/// The statement that `if`, a loop or `using` controls without braces.
fn embedded<'a>(owner: Node<'a>, child: Node<'a>) -> bool {
    if !child.kind().is_statement() || child.is(Kind::Block) {
        return false;
    }
    match owner.kind() {
        Kind::ElseClause => !child.is(Kind::IfStatement) || child.first_leaf().prev_leaf().is_some_and(|e| e.end_line() != child.line()),
        Kind::IfStatement | Kind::WhileStatement | Kind::ForStatement | Kind::ForeachStatement | Kind::DoStatement => {
            matches!(child.field(), Field::Body | Field::Consequence)
        }
        Kind::UsingStatement | Kind::LockStatement | Kind::FixedStatement => child.field() == Field::Body,
        _ => false,
    }
}

/// Part of an array that spans lines. Its elements may be lined up by hand.
fn in_table<'a>(n: Node<'a>) -> bool {
    n.ancestors().any(|p| {
        let from = if p.is(Kind::InitializerExpression) { p.first_leaf().prev_leaf().map_or(p.start(), Node::end) } else { p.start() };
        (is_array(p) || p.is(Kind::CollectionExpression)) && p.file().slice(from..p.end()).contains('\n')
    })
}

/// `{ 1, 2 }` for an array, whose elements may share lines.
fn is_array<'a>(initializer: Node<'a>) -> bool {
    initializer.is(Kind::InitializerExpression)
        && initializer.parent().is_some_and(|p| {
            let array = [Kind::ArrayCreationExpression, Kind::ImplicitArrayCreationExpression, Kind::StackallocExpression, Kind::VariableDeclarator];
            p.is_any(&array)
                || p.is(Kind::PropertyDeclaration)
                || is_array(p)
                || initializer.first_named().is_some_and(|e| !e.is(Kind::AssignmentExpression)) && !p.is(Kind::WithExpression)
        })
}

/// Inside of an interpolated string.
fn in_text<'a>(a: Node<'a>, b: Node<'a>) -> bool {
    let text = [Kind::StringContent, Kind::InterpolatedStart, Kind::InterpolatedEnd, Kind::InterpolationFormat];
    let part = |n: Node<'a>| n.is_any(&text) || n.parent().is_some_and(|p| p.is(Kind::InterpolationFormat));
    part(a) && !b.is_any(&[Kind::Semi]) && !a.is(Kind::InterpolatedEnd) || part(b) && !b.is(Kind::InterpolatedStart)
}

/// The line breaks of some whitespace, each the way it was written.
fn breaks(text: &str) -> String {
    text.split_inclusive('\n').filter(|l| l.ends_with('\n')).map(|l| if l.ends_with("\r\n") { "\r\n" } else { "\n" }).collect()
}

fn spaces(n: i32) -> String {
    " ".repeat(n.max(0) as usize)
}

/// The number of spaces between two tokens on one line; `None` leaves them alone.
fn space<'a>(style: &Style, a: Node<'a>, b: Node<'a>) -> Option<i32> {
    let bit = |on: bool| Some(i32::from(on));
    let (ka, kb) = (a.kind(), b.kind());
    let (pa, pb) = (a.parent_kind(), b.parent_kind());
    let word = |n: Node<'a>| n.text().starts_with(|c: char| c.is_alphanumeric() || matches!(c, '_' | '@' | '"' | '\'' | '$'));
    if ka == Kind::Bang && pa == Kind::PostfixUnaryExpression && pb == Kind::WithExpression {
        return None;
    }
    let declared = |n: Node<'a>| n.ancestors().find(|p| p.is(Kind::LocalDeclarationStatement));
    if style.ignore_declarations && declared(a).is_some_and(|d| d.contains(b)) {
        return None;
    }
    if kb == Kind::Semi {
        let head = pb == Kind::ForStatement;
        return bit(head && (ka == Kind::Semi && style.after_for_semicolon || style.before_for_semicolon));
    }
    if ka == Kind::Semi {
        return match kb {
            Kind::RParen if a.prev_leaf().filter(|p| p.is(Kind::Semi)).and_then(Node::prev_leaf).is_some_and(|p| p.is(Kind::LParen)) => Some(1),
            Kind::RParen => bit(style.in_control_parens),
            _ => bit(pa != Kind::ForStatement || style.after_for_semicolon),
        };
    }
    if pa == Kind::ArrayRankSpecifier && matches!((ka, kb), (Kind::Comma, Kind::Comma | Kind::RBracket) | (Kind::LBracket, Kind::Comma)) {
        return bit(style.in_empty_square);
    }
    // The options are about lists of values.
    let plain = |p: Kind| {
        let named = matches!(p, Kind::TypeParameterList | Kind::VariableDeclaration | Kind::EnumDeclaration);
        let parts = matches!(p, Kind::AttributeList | Kind::PropertyPatternClause | Kind::ForStatement | Kind::DeclarationList);
        named || parts || matches!(p, Kind::SwitchExpression | Kind::BaseList | Kind::TypeParameterConstraintsClause)
    };
    if kb == Kind::Comma && pb != Kind::Interpolation {
        return bit(style.before_comma && !plain(pb));
    }
    if kb == Kind::Comma || ka == Kind::Comma && pa == Kind::InterpolationAlignment || pa == Kind::Interpolation && ka == Kind::Comma {
        return Some(0);
    }
    if ka == Kind::Comma {
        return bit((style.after_comma || plain(pa)) && !matches!(kb, Kind::RBracket | Kind::Gt | Kind::RParen));
    }
    if ka == Kind::Dot && matches!(pa, Kind::MemberAccessExpression | Kind::QualifiedName) {
        return bit(style.after_dot);
    }
    if kb == Kind::Dot && matches!(pb, Kind::MemberAccessExpression | Kind::QualifiedName) {
        return bit(style.before_dot);
    }
    let dots = |k: Kind| matches!(k, Kind::Dot | Kind::ColonColon | Kind::Arrow);
    if dots(ka)
        || dots(kb)
        || pa == Kind::ConditionalAccessExpression && ka == Kind::Question
        || pb == Kind::ConditionalAccessExpression && kb == Kind::Question
    {
        return Some(0);
    }
    if matches!(ka, Kind::InterpolationOpen | Kind::InterpolationClose) || matches!(kb, Kind::InterpolationOpen | Kind::InterpolationClose) {
        return Some(0);
    }
    if ka == Kind::LBrace || kb == Kind::RBrace || kb == Kind::LBrace {
        return Some(i32::from(!matches!(ka, Kind::LParen | Kind::LBracket)));
    }
    let generic = |p: Kind| matches!(p, Kind::TypeArgumentList | Kind::TypeParameterList | Kind::FunctionPointerType);
    let index = |p: Kind| p == Kind::BracketedArgumentList;
    if ka == Kind::LBracket && index(pa) || kb == Kind::RBracket && index(pb) {
        return bit(style.in_square);
    }
    if ka == Kind::DotDot || kb == Kind::DotDot && pb == Kind::RangeExpression {
        return Some(i32::from(pa == Kind::SpreadElement));
    }
    let pointer = |p: Kind| p == Kind::FunctionPointerType;
    if ka == Kind::Lt && pointer(pa) || kb == Kind::Gt && pointer(pb) {
        return bit(style.in_parameters);
    }
    if pb == Kind::NewConstraint && kb == Kind::LParen || ka == Kind::Lt && generic(pa) {
        return Some(0);
    }
    if ka == Kind::RParen && pa == Kind::CastExpression {
        return bit(style.after_cast);
    }
    let square = |p: Kind| p != Kind::AttributeList;
    if ka == Kind::LBracket && kb == Kind::RBracket {
        return bit(style.in_empty_square);
    }
    if ka == Kind::LBracket && square(pa) || kb == Kind::RBracket && square(pb) {
        return bit(style.in_square);
    }
    if ka == Kind::LBracket || kb == Kind::RBracket {
        return Some(0);
    }
    if ka == Kind::RBracket && pa == Kind::AttributeList {
        return Some(i32::from(kb != Kind::LBracket));
    }
    if ka == Kind::LParen || kb == Kind::RParen {
        let empty = ka == Kind::LParen && kb == Kind::RParen;
        return bit(match if ka == Kind::LParen { pa } else { pb } {
            Kind::ParameterList if empty => style.in_empty_parameters,
            Kind::ParameterList => style.in_parameters,
            Kind::ArgumentList | Kind::AttributeArgumentList if empty => style.in_empty_arguments,
            Kind::ArgumentList | Kind::AttributeArgumentList => style.in_arguments,
            Kind::CastExpression => style.in_cast_parens,
            Kind::ParenthesizedExpression | Kind::ParenthesizedPattern => style.in_expression_parens,
            Kind::TypeofExpression | Kind::SizeofExpression | Kind::DefaultExpression => style.in_arguments,
            p if p.is_statement() || matches!(p, Kind::CatchDeclaration | Kind::CatchFilterClause) => style.in_control_parens,
            _ => false,
        });
    }
    if kb == Kind::LBracket {
        let list = matches!(
            pb,
            Kind::BracketedParameterList
                | Kind::ArrayRankSpecifier
                | Kind::ImplicitArrayCreationExpression
                | Kind::BracketedArgumentList
                | Kind::ElementAccessExpression
                | Kind::FunctionPointerType
        );
        return bit(!list || style.before_square);
    }
    if ka == Kind::Colon || kb == Kind::Colon {
        let before = kb == Kind::Colon;
        return Some(match if before { pb } else { pa } {
            Kind::BaseList => i32::from(if before { style.before_base_colon } else { style.after_base_colon }),
            Kind::ConstructorInitializer | Kind::TypeParameterConstraintsClause | Kind::ConditionalExpression => 1,
            Kind::Interpolation | Kind::InterpolationFormat => 0,
            _ => i32::from(!before),
        });
    }
    if kb == Kind::Lt && generic(pb) || ka == Kind::Lt && generic(pa) || kb == Kind::Gt && generic(pb) {
        return Some(0);
    }
    // Binary operators.
    let operator = |n: Node<'a>, p: Kind| matches!(p, Kind::BinaryExpression | Kind::AssignmentExpression) && n.parent().and_then(Node::operator) == Some(n);
    if operator(a, pa) || operator(b, pb) {
        return match style.binary {
            Binary::Spaces => Some(1),
            Binary::None => bit(word(a) && word(b)),
            Binary::Ignore => None,
        };
    }
    if style.binary == Binary::None && (ka == Kind::RParen || word(a)) && pb == Kind::RelationalPattern && !word(b) {
        return Some(1);
    }
    let compares = |n: Node<'a>, p: Kind| p == Kind::RelationalPattern && !word(n) && n.parent().is_some_and(|p| p.first_leaf() == n);
    if style.binary == Binary::None && (compares(a, pa) || compares(b, pb)) {
        return Some(0);
    }
    if kb == Kind::LParen {
        let list = matches!(pb, Kind::ArgumentList | Kind::AttributeArgumentList)
            || pb == Kind::ParameterList
                && !b.parent().and_then(Node::parent).is_some_and(|l| l.kind().is_lambda() && l.first_leaf() != a.first_leaf() && a.start() < l.start());
        if matches!(a.text(), "static" | "async" | "delegate") {
            return Some(1);
        }
        if pb == Kind::ParameterList && b.ancestors().nth(1).is_some_and(|l| l.kind().is_lambda() && l.start() < a.end() && l.start() <= a.start()) {
            return Some(1);
        }
        let call = matches!(pb, Kind::TypeofExpression | Kind::SizeofExpression | Kind::DefaultExpression | Kind::CheckedExpression)
            || matches!(pb, Kind::MakerefExpression | Kind::ReftypeExpression | Kind::RefvalueExpression | Kind::PositionalPatternClause);
        if matches!(pb, Kind::ArgumentList | Kind::AttributeArgumentList | Kind::TypeofExpression | Kind::SizeofExpression | Kind::DefaultExpression) {
            return bit(style.before_arguments);
        }
        if list {
            return bit(style.before_parameters && pb == Kind::ParameterList && a.text() != "extension");
        }
        if pb.is_statement() || matches!(pb, Kind::CatchDeclaration | Kind::CatchFilterClause) {
            return bit(style.after_keyword);
        }
        let prefix = pa == Kind::PrefixUnaryExpression || pa == Kind::CastExpression && ka == Kind::RParen;
        return Some(i32::from(!(list || call || prefix)));
    }
    if ka == Kind::Tilde || kb == Kind::Question && pb == Kind::NullableType || kb == Kind::Star && matches!(pb, Kind::PointerType | Kind::FunctionPointerType)
    {
        return Some(0);
    }
    if a.parent().is_some_and(|p| p.is(Kind::PrefixUnaryExpression) && p.first_leaf() == a) {
        return Some(0);
    }
    if pb == Kind::PostfixUnaryExpression && !word(b) && b.parent().is_some_and(|p| p.last_leaf() == b) {
        return Some(0);
    }
    Some(1)
}
