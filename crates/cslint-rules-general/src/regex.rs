//! Mistakes in regular expressions, found with a scanner that knows just enough of the syntax.
use cslint_lint::semantic::symbol::Const;
use cslint_lint::syntax::{Kind, Node};
use cslint_lint::{Check, Ctx, Edit, Safety};
use std::ops::Range;

pub const CHECKS: &[Check] = &[Check {
    ids: &["RegExpErrors", "RegExpInspections"],
    kinds: &[Kind::InvocationExpression, Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression],
    run: patterns,
}];

fn patterns<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    let regex = m.container.is_named("System.Text.RegularExpressions", "Regex");
    for (i, arg) in node.args().enumerate() {
        let named = arg.name().map(Node::text);
        let Some(p) = (match named {
            Some(n) => m.params.iter().find(|p| p.name == n),
            None => m.params.get(i),
        }) else {
            continue;
        };
        let syntax = || p.attributes.iter().any(|a| a.is("StringSyntaxAttribute") && a.const_arg(0).and_then(Const::as_str) == Some("Regex"));
        if !(regex && p.name == "pattern" || syntax()) {
            continue;
        }
        let Some(literal) = arg.expr().map(Node::unparen) else { continue };
        let Some(chars) = characters(literal) else { continue };
        let spaced = node.args().any(|a| a.text().contains("IgnorePatternWhitespace"));
        let mut scan = Scan { chars: &chars, at: 0, end: chars.last().map_or(literal.end(), |c| c.at.end), literal, spaced, found: Vec::new() };
        scan.pattern();
        for (id, at, message) in scan.found {
            let edits = if message.contains(" comes before ") {
                let span = ctx.file.slice(at.clone());
                if span.chars().count() == 3 && span.chars().nth(1) == Some('-') {
                    vec![Edit { range: at.clone(), text: span.chars().rev().collect() }]
                } else {
                    vec![]
                }
            } else {
                vec![]
            };
            ctx.report_fix(id, at, message, Safety::Suggestion, edits);
        }
    }
}

struct Char {
    value: char,
    at: Range<u32>,
    /// Written with an escape sequence of C#.
    escaped: bool,
}

/// The characters of a string literal with their places in the source.
fn characters<'a>(literal: Node<'a>) -> Option<Vec<Char>> {
    let text = literal.text();
    let interpolated = literal.is(Kind::InterpolatedStringExpression);
    if !literal.kind().is_string_literal() && !interpolated || interpolated && text.contains(['{', '}']) || text.ends_with("u8") {
        return None;
    }
    let open = text.find('"')?;
    let quotes = text[open..].bytes().take_while(|b| *b == b'"').count();
    let (verbatim, raw) = (text[..open].contains('@'), quotes >= 3 && !text[..open].contains('@') && text.len() > 2 * quotes);
    let quotes = if raw { quotes } else { 1 };
    if raw && text.contains('\n') || text.len() < open + 2 * quotes {
        return None;
    }
    let (from, to) = (open + quotes, text.len() - quotes);
    let base = literal.start();
    let mut out = Vec::new();
    let mut rest = text[from..to].char_indices().peekable();
    while let Some((i, c)) = rest.next() {
        let mut value = c;
        let mut escaped = false;
        if verbatim && c == '"' {
            rest.next();
        } else if !verbatim && !raw && c == '\\' {
            let (_, next) = rest.next()?;
            escaped = next != '\\';
            value = match next {
                '\\' | '"' | '\'' => next,
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                '0' => '\0',
                'a' => '\u{7}',
                'b' => '\u{8}',
                'f' => '\u{c}',
                'v' => '\u{b}',
                'e' => '\u{1b}',
                _ => return None,
            };
        }
        let end = rest.peek().map_or(to - from, |(j, _)| *j);
        out.push(Char { value, at: base + (from + i) as u32..base + (from + end) as u32, escaped });
    }
    Some(out)
}

struct Scan<'a> {
    chars: &'a [Char],
    at: usize,
    /// Where the content of the literal ends.
    end: u32,
    literal: Node<'a>,
    /// White space and comments are ignored.
    spaced: bool,
    found: Vec<(&'static str, Range<u32>, String)>,
}

#[derive(Clone, Copy, PartialEq)]
enum Before {
    Nothing,
    Item,
    /// An anchor and the index where ReSharper starts to mark it.
    Anchor(usize),
    Quantifier,
}

const ERROR: &str = "RegExpErrors";
const INSPECTION: &str = "RegExpInspections";

impl Scan<'_> {
    fn peek(&self, ahead: usize) -> Option<char> {
        self.chars.get(self.at + ahead).map(|c| c.value)
    }

    fn span(&self, from: usize, to: usize) -> Range<u32> {
        self.chars[from].at.start..self.chars[to - 1].at.end
    }

    fn pattern(&mut self) {
        let mut open: Vec<usize> = Vec::new();
        let mut before = Before::Nothing;
        while let Some(c) = self.peek(0) {
            let start = self.at;
            match c {
                '\\' => {
                    if !self.escape() {
                        return;
                    }
                    let anchor = matches!(self.chars[start + 1].value, 'b' | 'B' | 'A' | 'Z' | 'z' | 'G');
                    before = if anchor { Before::Anchor(start + 1) } else { Before::Item };
                }
                '[' => {
                    if !self.class() {
                        let close = self.literal.end() - 1..self.literal.end();
                        self.found.push((ERROR, self.literal.range(), "The pattern ends inside of a character class".into()));
                        self.found.push((ERROR, self.chars[start].at.start..self.literal.end(), "This character class is not closed".into()));
                        self.found.push((ERROR, close, "A `]` is missing".into()));
                        return;
                    }
                    before = Before::Item;
                }
                '(' => {
                    if self.peek(1) == Some('?') && self.peek(2) == Some('#') {
                        while self.peek(0).is_some_and(|c| c != ')') {
                            self.at += 1;
                        }
                        self.at += 1;
                        continue;
                    }
                    self.at += 1;
                    match self.group_header() {
                        Header::Opens => {
                            open.push(start);
                            before = Before::Nothing;
                        }
                        Header::Options => before = Before::Item,
                        Header::Unknown => {
                            if self.at == start + 1 && self.peek(1).is_some_and(|c| c != '<' && c != '\'') {
                                self.found.push((ERROR, self.span(start, start + 2), "Nothing known starts like this".into()));
                            }
                            return;
                        }
                    }
                }
                ')' => {
                    if open.pop().is_none() {
                        self.found.push((ERROR, self.chars[start].at.start..self.literal.end(), "Nothing opens this group".into()));
                        return;
                    }
                    self.at += 1;
                    before = Before::Item;
                }
                '|' => {
                    self.at += 1;
                    before = Before::Nothing;
                }
                '^' | '$' => {
                    self.at += 1;
                    before = Before::Anchor(start);
                }
                '*' | '+' | '?' => {
                    self.at += 1;
                    before = self.quantifier(start, before);
                }
                '{' if self.count() => before = self.quantifier(start, before),
                '#' if self.spaced => {
                    while self.peek(0).is_some_and(|c| c != '\n') {
                        self.at += 1;
                    }
                }
                c if self.spaced && c.is_whitespace() => self.at += 1,
                _ => {
                    if c == '{' && self.peek(1) == Some(',') {
                        self.found.push((ERROR, self.chars[start].at.clone(), "A number is missing after `{`".into()));
                    }
                    self.at += 1;
                    before = Before::Item;
                }
            }
        }
        // The literal ends right after `(?<name>`.
        if let Some(start) = open.last().filter(|_| before == Before::Nothing && self.chars.last().is_some_and(|c| c.value != '|')) {
            let close = self.literal.end() - 1..self.literal.end();
            self.found.push((ERROR, self.literal.range(), "The pattern ends inside of a group".into()));
            self.found.push((ERROR, self.chars[*start].at.start..self.literal.end(), "This group is not closed".into()));
            self.found.push((ERROR, close, "A `)` is missing".into()));
            return;
        }
        for start in open {
            self.found.push((ERROR, self.chars[start].at.start..self.end, "This group is not closed".into()));
        }
    }

    /// Skips an escape sequence. False when the pattern ends in the middle.
    fn escape(&mut self) -> bool {
        let start = self.at;
        let Some(next) = self.peek(1) else {
            self.found.push((ERROR, self.literal.range(), "The pattern ends with a backslash".into()));
            return false;
        };
        let hex = |s: &Self, n: usize| (2..2 + n).all(|i| s.peek(i).is_some_and(|c| c.is_ascii_hexdigit()));
        let (length, valid) = match next {
            'x' if hex(self, 2) => (4, true),
            'u' if hex(self, 4) => (6, true),
            'c' => (3, self.peek(2).is_some_and(|c| ('@'..='_').contains(&c) || c.is_ascii_lowercase())),
            'k' | 'p' | 'P' => {
                let close = match self.peek(2) {
                    Some('<') if next == 'k' => '>',
                    Some('\'') if next == 'k' => '\'',
                    Some('{') if next != 'k' => '}',
                    _ => '\0',
                };
                let length = (3..self.chars.len() - self.at).find(|i| self.peek(*i) == Some(close));
                (length.map_or(2, |l| l + 1), length.is_some())
            }
            'w' | 'W' | 's' | 'S' | 'd' | 'D' | 'b' | 'B' | 'A' | 'Z' | 'z' | 'G' | 't' | 'r' | 'n' | 'a' | 'e' | 'f' | 'v' => (2, true),
            c => (2, !c.is_alphabetic() && c != '_'),
        };
        if !valid {
            self.found.push((ERROR, self.span(start, start + 2), format!("`\\{next}` has no meaning here")));
        }
        self.at += if valid { length } else { 2 };
        true
    }

    /// Skips `[…]`. False when it is not closed.
    fn class(&mut self) -> bool {
        self.at += 1 + usize::from(self.peek(1) == Some('^'));
        let first = self.at;
        let mut previous: Option<usize> = None;
        loop {
            let Some(c) = self.peek(0) else { return false };
            if c == ']' && self.at > first {
                self.at += 1;
                return true;
            }
            if c == '-' && self.peek(1) == Some('[') && self.at > first {
                self.at += 1;
                if !self.class() {
                    return false;
                }
                continue;
            }
            if c == '\\' {
                if !self.escape() {
                    return false;
                }
                previous = None;
                continue;
            }
            if let (Some(from), '-', Some(to)) = (previous, c, self.peek(1)) {
                if !matches!(to, ']' | '\\' | '[') {
                    let ends = [from, self.at + 1];
                    let plain = ends.iter().all(|i| !self.chars[*i].escaped);
                    if plain && self.chars[from].value > to {
                        let at = self.span(from, self.at + 2);
                        self.found.push((INSPECTION, at, format!("`{to}` comes before `{}`", self.chars[from].value)));
                    }
                    self.at += 2;
                    previous = None;
                    continue;
                }
            }
            previous = Some(self.at);
            self.at += 1;
        }
    }

    /// Skips what follows `(`.
    fn group_header(&mut self) -> Header {
        if self.peek(0) != Some('?') {
            return Header::Opens;
        }
        match (self.peek(1), self.peek(2)) {
            (Some(':' | '=' | '!' | '>'), _) => self.at += 2,
            (Some('<'), Some('=' | '!')) => self.at += 3,
            (Some(quote @ ('<' | '\'')), _) => {
                let close = if quote == '<' { '>' } else { '\'' };
                let Some(length) = (2..self.chars.len() - self.at).find(|i| self.peek(*i) == Some(close)) else { return Header::Unknown };
                self.at += length + 1;
            }
            // `(?(condition)yes|no)`; the condition is a group itself.
            (Some('('), _) => self.at += 1,
            _ => {
                let mut length = 1;
                while self.peek(length).is_some_and(|c| matches!(c, 'i' | 'm' | 'n' | 's' | 'x' | '-' | '+')) {
                    length += 1;
                }
                let options: String = (1..length).filter_map(|i| self.peek(i)).collect();
                self.spaced |= options.split('-').next().is_some_and(|on| on.contains('x'));
                let kind = match self.peek(length) {
                    Some(')') => Header::Options,
                    Some(':') => Header::Opens,
                    _ => return Header::Unknown,
                };
                self.at += length + 1;
                return kind;
            }
        }
        Header::Opens
    }

    /// Skips `{2}`, `{2,}` or `{2,3}`; other braces are plain text.
    fn count(&mut self) -> bool {
        let rest = &self.chars[self.at + 1..];
        let Some(length) = rest.iter().position(|c| c.value == '}') else { return false };
        let text: String = rest[..length].iter().map(|c| c.value).collect();
        let (low, high) = text.split_once(',').map_or((text.as_str(), None), |(l, h)| (l, Some(h)));
        let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
        if low.is_empty() || !digits(low) || !digits(high.unwrap_or("")) {
            return false;
        }
        let start = self.at;
        self.at += length + 2;
        let number = |s: &str| s.parse::<i32>();
        let mut from = start + 1;
        for part in [Some(low), high].into_iter().flatten() {
            if !part.is_empty() && number(part).is_err() {
                self.found.push((INSPECTION, self.span(from, from + part.len()), "The number is too large".into()));
            }
            from += part.len() + 1;
        }
        if let (Ok(l), Some(Ok(h))) = (number(low), high.map(number)) {
            if l > h {
                self.found.push((INSPECTION, self.span(start, self.at), format!("{l} is more than {h}")));
            }
        }
        true
    }

    fn quantifier(&mut self, start: usize, before: Before) -> Before {
        let at = self.span(start, self.at);
        let text: String = self.chars[start..self.at].iter().map(|c| c.value).collect();
        match before {
            Before::Nothing => self.found.push((INSPECTION, at, format!("There is nothing for `{text}` to repeat"))),
            Before::Quantifier => self.found.push((INSPECTION, at, format!("`{text}` repeats something that is repeated already"))),
            Before::Anchor(from) => self.found.push((INSPECTION, self.span(from, self.at), "Repeating an anchor changes nothing".into())),
            Before::Item => {}
        }
        // `a+?` takes as little as possible.
        if self.peek(0) == Some('?') {
            self.at += 1;
        }
        Before::Quantifier
    }
}

enum Header {
    Opens,
    Options,
    Unknown,
}
