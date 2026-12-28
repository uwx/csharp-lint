//! Lexer and preprocessor. Comments, directives and inactive `#if` text are recorded separately, so
//! the parser only sees tokens. Interpolated strings are flattened into start, content, hole and end
//! tokens; `>` is always a single token and joined by the expression parser.

use super::Kind;
use rustc_hash::FxHashSet;
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Comment {
    pub start: u32,
    pub end: u32,
    /// `///` or `/** */`.
    pub doc: bool,
    pub block: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DirectiveKind {
    If,
    Elif,
    Else,
    Endif,
    Define,
    Undef,
    Region,
    Endregion,
    Nullable,
    Pragma,
    Warning,
    Error,
    Line,
    /// `#!`, `#:` and anything unrecognized.
    Other,
}

#[derive(Clone, Debug)]
pub struct Directive {
    pub kind: DirectiveKind,
    pub start: u32,
    pub end: u32,
    /// Text after the directive name, trimmed, without a trailing comment.
    pub argument: String,
    /// False inside a skipped `#if` branch.
    pub active: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Token {
    pub kind: Kind,
    pub start: u32,
    pub end: u32,
}

pub struct Lexed {
    pub tokens: Vec<Token>,
    pub comments: Vec<Comment>,
    pub directives: Vec<Directive>,
    pub inactive: Vec<Range<u32>>,
}

struct Conditional {
    parent_active: bool,
    taken: bool,
    active: bool,
}

struct Lexer<'a> {
    text: &'a str,
    bytes: &'a [u8],
    pos: usize,
    comments: Vec<Comment>,
    tokens: Vec<Token>,
}

pub fn lex(text: &str, defines: &FxHashSet<String>) -> Lexed {
    let mut s = Lexer { text, bytes: text.as_bytes(), pos: 0, comments: Vec::new(), tokens: Vec::with_capacity(text.len() / 5) };
    let mut defines = defines.clone();
    let mut directives: Vec<Directive> = Vec::new();
    let mut inactive = Vec::new();
    let mut stack: Vec<Conditional> = Vec::new();
    let mut skip_from: Option<usize> = None;
    let mut line_start = true;
    if text.starts_with('\u{feff}') {
        s.pos = 3;
    }
    while s.pos < s.bytes.len() {
        let active = stack.last().is_none_or(|c| c.active);
        let byte = s.bytes[s.pos];
        if line_start && byte == b'#' {
            let start = s.pos;
            let end = s.line_end(start);
            let directive = parse_directive(text, start, end, active);
            match directive.kind {
                DirectiveKind::If => {
                    let value = active && evaluate(&directive.argument, &defines);
                    stack.push(Conditional { parent_active: active, taken: value, active: value });
                }
                DirectiveKind::Elif => {
                    if let Some(top) = stack.last_mut() {
                        top.active = top.parent_active && !top.taken && evaluate(&directive.argument, &defines);
                        top.taken |= top.active;
                    }
                }
                DirectiveKind::Else => {
                    if let Some(top) = stack.last_mut() {
                        top.active = top.parent_active && !top.taken;
                        top.taken = true;
                    }
                }
                DirectiveKind::Endif => {
                    stack.pop();
                }
                DirectiveKind::Define if active => {
                    defines.insert(directive.argument.clone());
                }
                DirectiveKind::Undef if active => {
                    defines.remove(&directive.argument);
                }
                _ => {}
            }
            directives.push(directive);
            s.pos = end;
            let now_active = stack.last().is_none_or(|c| c.active);
            match (skip_from, now_active) {
                (None, false) => skip_from = Some(end),
                (Some(from), true) => {
                    inactive.push(from as u32..start as u32);
                    skip_from = None;
                }
                _ => {}
            }
            continue;
        }
        if byte == b'\n' {
            line_start = true;
            s.pos += 1;
            continue;
        }
        if byte.is_ascii_whitespace() {
            s.pos += 1;
            continue;
        }
        line_start = false;
        if active {
            s.token();
        } else {
            s.pos = s.line_end(s.pos);
        }
    }
    if let Some(from) = skip_from {
        inactive.push(from as u32..text.len() as u32);
    }

    let end = text.len() as u32;
    s.tokens.push(Token { kind: Kind::Eof, start: end, end });
    Lexed { tokens: s.tokens, comments: s.comments, directives, inactive }
}

fn parse_directive(text: &str, start: usize, end: usize, active: bool) -> Directive {
    let body = text[start + 1..end].trim();
    let name_len = body.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(body.len());
    let (name, argument) = body.split_at(name_len);
    let kind = match name {
        "if" => DirectiveKind::If,
        "elif" => DirectiveKind::Elif,
        "else" => DirectiveKind::Else,
        "endif" => DirectiveKind::Endif,
        "define" => DirectiveKind::Define,
        "undef" => DirectiveKind::Undef,
        "region" => DirectiveKind::Region,
        "endregion" => DirectiveKind::Endregion,
        "nullable" => DirectiveKind::Nullable,
        "pragma" => DirectiveKind::Pragma,
        "warning" => DirectiveKind::Warning,
        "error" => DirectiveKind::Error,
        "line" => DirectiveKind::Line,
        _ => DirectiveKind::Other,
    };
    let argument = match kind {
        DirectiveKind::Region | DirectiveKind::Endregion | DirectiveKind::Warning | DirectiveKind::Error => argument,
        DirectiveKind::Other => body,
        _ => argument.split("//").next().unwrap_or(""),
    };
    Directive { kind, start: start as u32, end: end as u32, argument: argument.trim().to_string(), active }
}

/// Evaluates a `#if` expression.
pub fn evaluate(expression: &str, defines: &FxHashSet<String>) -> bool {
    struct P<'a> {
        s: &'a str,
        defines: &'a FxHashSet<String>,
    }
    impl P<'_> {
        fn eat(&mut self, token: &str) -> bool {
            self.s = self.s.trim_start();
            match self.s.strip_prefix(token) {
                Some(rest) => {
                    self.s = rest;
                    true
                }
                None => false,
            }
        }
        fn or(&mut self) -> bool {
            let mut value = self.and();
            while self.eat("||") {
                value |= self.and();
            }
            value
        }
        fn and(&mut self) -> bool {
            let mut value = self.equality();
            while self.eat("&&") {
                value &= self.equality();
            }
            value
        }
        fn equality(&mut self) -> bool {
            let mut value = self.unary();
            loop {
                if self.eat("==") {
                    value = value == self.unary();
                } else if self.eat("!=") {
                    value = value != self.unary();
                } else {
                    return value;
                }
            }
        }
        fn unary(&mut self) -> bool {
            if self.eat("!") {
                return !self.unary();
            }
            if self.eat("(") {
                let value = self.or();
                self.eat(")");
                return value;
            }
            self.s = self.s.trim_start();
            let len = self.s.find(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or(self.s.len());
            let (name, rest) = self.s.split_at(len);
            self.s = rest;
            match name {
                "true" => true,
                "" | "false" => false,
                _ => self.defines.contains(name),
            }
        }
    }
    P { s: expression, defines }.or()
}

impl Lexer<'_> {
    /// Offset of the line terminator (or end of file) at or after `from`.
    fn line_end(&self, from: usize) -> usize {
        let end = self.bytes[from..].iter().position(|&b| b == b'\n').map_or(self.bytes.len(), |p| from + p);
        if end > from && self.bytes[end - 1] == b'\r' { end - 1 } else { end }
    }

    fn at(&self, offset: usize) -> u8 {
        self.bytes.get(self.pos + offset).copied().unwrap_or(0)
    }

    fn run(&self, from: usize, byte: u8) -> usize {
        self.bytes[from.min(self.bytes.len())..].iter().take_while(|&&b| b == byte).count()
    }

    fn push(&mut self, kind: Kind, start: usize) {
        if start < self.pos {
            self.tokens.push(Token { kind, start: start as u32, end: self.pos as u32 });
        }
    }

    fn token(&mut self) {
        let start = self.pos;
        match self.at(0) {
            b'/' if self.at(1) == b'/' => {
                let end = self.line_end(start);
                let doc = self.at(2) == b'/' && self.at(3) != b'/';
                self.comments.push(Comment { start: start as u32, end: end as u32, doc, block: false });
                self.pos = end;
            }
            b'/' if self.at(1) == b'*' => {
                let end = self.text[start + 2..].find("*/").map_or(self.bytes.len(), |p| start + p + 4);
                let doc = self.at(2) == b'*' && self.at(3) != b'/' && self.at(3) != b'*';
                self.comments.push(Comment { start: start as u32, end: end as u32, doc, block: true });
                self.pos = end;
            }
            b'\'' => {
                self.char_literal();
                self.push(Kind::CharacterLiteral, start);
            }
            b'"' => self.string(start, 0, false),
            b'@' if self.at(1) == b'"' => {
                self.pos += 1;
                self.string(start, 0, true);
            }
            b'@' if self.at(1) == b'$' && self.at(2) == b'"' => {
                self.pos += 2;
                self.string(start, 1, true);
            }
            b'$' => {
                let dollars = self.run(start, b'$');
                self.pos += dollars;
                let verbatim = self.at(0) == b'@';
                self.pos += usize::from(verbatim);
                if self.at(0) == b'"' {
                    self.string(start, dollars, verbatim);
                } else {
                    self.push(Kind::Error, start);
                }
            }
            b'.' if self.at(1).is_ascii_digit() => self.number(),
            b if b.is_ascii_digit() => self.number(),
            b if b == b'_' || b == b'@' || b == b'\\' || b.is_ascii_alphabetic() || b >= 0x80 => self.word(),
            _ => match Kind::punctuator(&self.bytes[start..]) {
                Some((kind, len)) => {
                    self.pos += len;
                    self.push(kind, start);
                }
                None => {
                    self.pos += 1;
                    self.push(Kind::Error, start);
                }
            },
        }
    }

    fn word(&mut self) {
        let start = self.pos;
        if self.at(0) == b'@' {
            self.pos += 1;
        }
        while let Some(c) = self.text[self.pos..].chars().next() {
            if c == '\\' && matches!(self.at(1), b'u' | b'U') {
                self.pos += if self.at(1) == b'u' { 6 } else { 10 };
            } else if c == '_' || c.is_alphanumeric() || (!c.is_ascii() && !c.is_whitespace() && c.is_alphabetic()) {
                self.pos += c.len_utf8();
            } else {
                break;
            }
        }
        self.pos = self.pos.min(self.bytes.len());
        if self.pos == start {
            let c = self.text[start..].chars().next().map_or(1, char::len_utf8);
            self.pos += c;
            if !self.text[start..self.pos].trim().is_empty() {
                self.push(Kind::Error, start);
            }
            return;
        }
        let text = &self.text[start..self.pos];
        let kind = match Kind::keyword(text) {
            Some(Kind::KwTrue | Kind::KwFalse) => Kind::BooleanLiteral,
            Some(Kind::KwNull) => Kind::NullLiteral,
            Some(kind) => kind,
            None => Kind::Identifier,
        };
        self.push(kind, start);
    }

    fn number(&mut self) {
        let start = self.pos;
        let mut real = false;
        if self.at(0) == b'0' && matches!(self.at(1), b'x' | b'X' | b'b' | b'B') {
            self.pos += 2;
            while self.at(0) == b'_' || self.at(0).is_ascii_hexdigit() {
                self.pos += 1;
            }
        } else {
            self.digits();
            if self.at(0) == b'.' && self.at(1).is_ascii_digit() {
                real = true;
                self.pos += 1;
                self.digits();
            }
            if matches!(self.at(0), b'e' | b'E') && (self.at(1).is_ascii_digit() || (matches!(self.at(1), b'+' | b'-') && self.at(2).is_ascii_digit())) {
                real = true;
                self.pos += 2;
                self.digits();
            }
            if matches!(self.at(0), b'f' | b'F' | b'd' | b'D' | b'm' | b'M') {
                real = true;
                self.pos += 1;
            }
        }
        while matches!(self.at(0), b'u' | b'U' | b'l' | b'L') && !real {
            self.pos += 1;
        }
        self.push(if real { Kind::RealLiteral } else { Kind::IntegerLiteral }, start);
    }

    fn digits(&mut self) {
        while self.at(0) == b'_' || self.at(0).is_ascii_digit() {
            self.pos += 1;
        }
    }

    fn char_literal(&mut self) {
        self.pos += 1;
        while self.pos < self.bytes.len() {
            match self.bytes[self.pos] {
                b'\\' => self.pos += 2,
                b'\'' => {
                    self.pos += 1;
                    return;
                }
                b'\n' => return,
                _ => self.pos += 1,
            }
        }
        self.pos = self.pos.min(self.bytes.len());
    }

    /// Lexes a string whose opening quote is at `pos` and whose prefix began at `start`.
    fn string(&mut self, start: usize, dollars: usize, verbatim: bool) {
        let quotes = self.run(self.pos, b'"');
        let raw = quotes >= 3 && !verbatim;
        let interpolated = dollars > 0;
        self.pos += if raw { quotes } else { 1 };
        if interpolated {
            self.push(Kind::InterpolatedStart, start);
        }
        let mut content = self.pos;
        let mut close = None;
        while self.pos < self.bytes.len() {
            match self.bytes[self.pos] {
                b'"' if raw => {
                    let run = self.run(self.pos, b'"');
                    self.pos += run;
                    if run >= quotes {
                        close = Some(self.pos - quotes);
                        break;
                    }
                }
                b'"' if verbatim && self.at(1) == b'"' => self.pos += 2,
                b'"' => {
                    close = Some(self.pos);
                    self.pos += 1;
                    break;
                }
                b'\\' if !verbatim && !raw => self.pos += 2,
                b'\n' if !verbatim && !raw => break,
                b'{' if interpolated => {
                    let run = self.run(self.pos, b'{');
                    let opens = if raw { run >= dollars } else { run % 2 == 1 };
                    if !opens {
                        self.pos += run;
                        continue;
                    }
                    let braces = if raw { dollars } else { 1 };
                    self.pos += run - braces;
                    self.push(Kind::StringContent, content);
                    let open = self.pos;
                    self.pos += braces;
                    self.push(Kind::InterpolationOpen, open);
                    self.hole(braces);
                    content = self.pos;
                }
                _ => self.pos += 1,
            }
        }
        self.pos = self.pos.min(self.bytes.len());
        if interpolated {
            let end = self.pos;
            if let Some(close) = close {
                self.pos = close;
                self.push(Kind::StringContent, content);
                self.pos = end;
                self.push(Kind::InterpolatedEnd, close);
            } else {
                self.push(Kind::StringContent, content);
            }
            return;
        }
        if matches!(self.at(0), b'u' | b'U') && self.at(1) == b'8' {
            self.pos += 2;
        }
        let kind = match (raw, verbatim) {
            (true, _) => Kind::RawStringLiteral,
            (_, true) => Kind::VerbatimStringLiteral,
            _ => Kind::StringLiteral,
        };
        self.push(kind, start);
    }

    /// Lexes an interpolation hole up to and including its closing braces.
    fn hole(&mut self, braces: usize) {
        let mut depth = 0usize;
        while self.pos < self.bytes.len() {
            match self.bytes[self.pos] {
                b if b.is_ascii_whitespace() => self.pos += 1,
                b'}' if depth == 0 => {
                    let start = self.pos;
                    self.pos += self.run(self.pos, b'}').min(braces);
                    self.push(Kind::InterpolationClose, start);
                    return;
                }
                b':' if depth == 0 && self.at(1) != b':' => {
                    let start = self.pos;
                    while self.pos < self.bytes.len() && !matches!(self.bytes[self.pos], b'}' | b'\n') {
                        self.pos += 1;
                    }
                    self.push(Kind::InterpolationFormat, start);
                }
                b => {
                    match b {
                        b'{' | b'(' | b'[' => depth += 1,
                        b'}' | b')' | b']' => depth = depth.saturating_sub(1),
                        _ => {}
                    }
                    self.token();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(source: &str, defines: &[&str]) -> Vec<String> {
        let defines = defines.iter().map(ToString::to_string).collect();
        lex(source, &defines).tokens.iter().map(|t| source[t.start as usize..t.end as usize].to_string()).collect()
    }

    #[test]
    fn inactive_branches_are_skipped() {
        let source = "#if A && !B\nint a;\n#elif C\nint b;\n#else\nint c;\n#endif\n";
        assert_eq!(texts(source, &["C"]), ["int", "b", ";", ""]);
    }

    #[test]
    fn directive_and_comment_lookalikes_in_strings_survive() {
        let source = "\"\"\"\n#if X\n// no\n\"\"\" $\"{(x ? \"//\" : \"y\")}\" // yes\n";
        let lexed = lex(source, &FxHashSet::default());
        assert!(lexed.directives.is_empty());
        assert_eq!(lexed.comments.len(), 1);
    }

    #[test]
    fn interpolation_holes_are_tokenized() {
        assert_eq!(texts("$\"a{{{x,3:X2}b\"", &[]), ["$\"", "a{{", "{", "x", ",", "3", ":X2", "}", "b", "\"", ""]);
    }
}
