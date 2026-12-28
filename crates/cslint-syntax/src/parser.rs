//! Recursive-descent parser for C# 14+. It never fails: unexpected tokens become `Error` nodes and
//! parsing continues, so rules can still run on the healthy parts of a file.

use super::lexer::Token;
use super::{Field, Kind, NodeData, SyntaxError};
use Kind as K;

const NONE: u32 = u32::MAX;

#[derive(Clone, Copy)]
enum Event {
    Start {
        kind: Kind,
        field: Field,
        forward: u32,
    },
    Finish,
    Token {
        kind: Kind,
        field: Field,
        start: u32,
        end: u32,
    },
    /// An abandoned start.
    Dead,
}

/// Index of an open `Start` event.
type Mark = u32;
/// Index of the `Start` event of a finished node, or of a `Token` event.
type Done = u32;

struct Parser<'a> {
    text: &'a str,
    tokens: &'a [Token],
    /// Matching closer for every opening bracket token.
    matching: Vec<u32>,
    pos: usize,
    events: Vec<Event>,
    errors: Vec<SyntaxError>,
    /// `x => y` is an arm separator, not a lambda (`when` clauses of switch expressions).
    no_lambda: bool,
    in_query: bool,
    /// Loosest operator allowed in a constant pattern; `is` operands stop at `&&` and friends.
    constant_precedence: u8,
}

pub(super) fn parse(text: &str, tokens: &[Token]) -> (Vec<NodeData>, Vec<SyntaxError>) {
    let mut parser = Parser {
        text,
        tokens,
        matching: match_brackets(tokens),
        pos: 0,
        events: Vec::with_capacity(tokens.len() * 3),
        errors: Vec::new(),
        no_lambda: false,
        in_query: false,
        constant_precedence: 3,
    };
    parser.compilation_unit();
    let nodes = build(parser.events, text.len() as u32);
    (nodes, parser.errors)
}

fn match_brackets(tokens: &[Token]) -> Vec<u32> {
    let mut matching = vec![NONE; tokens.len()];
    let mut stack: Vec<(usize, Kind)> = Vec::new();
    for (i, t) in tokens.iter().enumerate() {
        match t.kind {
            K::LParen => stack.push((i, K::RParen)),
            K::LBracket => stack.push((i, K::RBracket)),
            K::LBrace => stack.push((i, K::RBrace)),
            K::RParen | K::RBracket | K::RBrace => {
                if let Some(p) = stack.iter().rposition(|(_, k)| *k == t.kind) {
                    matching[stack[p].0] = i as u32;
                    stack.truncate(p);
                }
            }
            _ => {}
        }
    }
    matching
}

fn build(mut events: Vec<Event>, text_len: u32) -> Vec<NodeData> {
    let mut nodes: Vec<NodeData> = Vec::with_capacity(events.len());
    let mut stack: Vec<u32> = Vec::new();
    let mut chain = Vec::new();
    for i in 0..events.len() {
        match std::mem::replace(&mut events[i], Event::Dead) {
            Event::Dead => {}
            Event::Start { kind, field, forward } => {
                chain.push((kind, field));
                let mut next = forward;
                while next != NONE {
                    match std::mem::replace(&mut events[next as usize], Event::Dead) {
                        Event::Start { kind, field, forward } => {
                            chain.push((kind, field));
                            next = forward;
                        }
                        _ => break,
                    }
                }
                for (kind, field) in chain.drain(..).rev() {
                    let id = nodes.len() as u32;
                    nodes.push(NodeData { kind, field, start: NONE, end: 0, parent: stack.last().copied().unwrap_or(0), subtree_end: id + 1 });
                    stack.push(id);
                }
            }
            Event::Finish => {
                if let Some(id) = stack.pop() {
                    let next = nodes.len() as u32;
                    nodes[id as usize].subtree_end = next;
                    if nodes[id as usize].start == NONE {
                        // Empty node: collapse to the end of whatever precedes it.
                        let at = nodes[..id as usize].iter().rev().find(|n| n.start != NONE).map_or(0, |n| n.end);
                        nodes[id as usize].start = at;
                        nodes[id as usize].end = at;
                    }
                    if let Some(&parent) = stack.last() {
                        let (start, end) = (nodes[id as usize].start, nodes[id as usize].end);
                        let parent = &mut nodes[parent as usize];
                        parent.start = parent.start.min(start);
                        parent.end = parent.end.max(end);
                    }
                }
            }
            Event::Token { kind, field, start, end } => {
                let id = nodes.len() as u32;
                let parent = stack.last().copied().unwrap_or(0);
                nodes.push(NodeData { kind, field, start, end, parent, subtree_end: id + 1 });
                // Wrapping a bare token (see `precede`) is resolved before emission.
                let parent = &mut nodes[parent as usize];
                parent.start = parent.start.min(start);
                parent.end = parent.end.max(end);
            }
        }
    }
    if let Some(root) = nodes.first_mut() {
        root.start = 0;
        root.end = text_len;
    }
    nodes
}

fn binary_precedence(kind: Kind) -> u8 {
    match kind {
        K::QuestionQuestion => 3,
        K::PipePipe => 4,
        K::AmpAmp => 5,
        K::Pipe => 6,
        K::Caret => 7,
        K::Amp => 8,
        K::EqEq | K::BangEq => 9,
        K::Lt | K::Gt | K::LtEq | K::GtEq | K::KwIs | K::KwAs => 10,
        K::LtLt | K::GtGt | K::GtGtGt => 11,
        K::Plus | K::Minus => 12,
        K::Star | K::Slash | K::Percent => 13,
        _ => 0,
    }
}

fn is_assignment(kind: Kind) -> bool {
    matches!(
        kind,
        K::Eq
            | K::PlusEq
            | K::MinusEq
            | K::StarEq
            | K::SlashEq
            | K::PercentEq
            | K::AmpEq
            | K::PipeEq
            | K::CaretEq
            | K::LtLtEq
            | K::GtGtEq
            | K::GtGtGtEq
            | K::QuestionQuestionEq
    )
}

fn is_predefined(kind: Kind) -> bool {
    matches!(
        kind,
        K::KwBool
            | K::KwByte
            | K::KwChar
            | K::KwDecimal
            | K::KwDouble
            | K::KwFloat
            | K::KwInt
            | K::KwLong
            | K::KwObject
            | K::KwSbyte
            | K::KwShort
            | K::KwString
            | K::KwUint
            | K::KwUlong
            | K::KwUshort
            | K::KwVoid
    )
}

fn is_modifier_keyword(kind: Kind) -> bool {
    matches!(
        kind,
        K::KwPublic
            | K::KwPrivate
            | K::KwProtected
            | K::KwInternal
            | K::KwStatic
            | K::KwAbstract
            | K::KwSealed
            | K::KwVirtual
            | K::KwOverride
            | K::KwNew
            | K::KwReadonly
            | K::KwExtern
            | K::KwUnsafe
            | K::KwVolatile
            | K::KwConst
            | K::KwFixed
            | K::KwRef
    )
}

impl Parser<'_> {
    // ---- tokens ----

    fn nth(&self, n: usize) -> Kind {
        self.kind_at(self.pos + n)
    }

    fn kind_at(&self, i: usize) -> Kind {
        self.tokens.get(i).map_or(K::Eof, |t| t.kind)
    }

    fn text_at(&self, i: usize) -> &str {
        self.tokens.get(i).map_or("", |t| &self.text[t.start as usize..t.end as usize])
    }

    fn cur(&self) -> Kind {
        self.nth(0)
    }

    fn at(&self, kind: Kind) -> bool {
        self.cur() == kind
    }

    fn at_word(&self, word: &str) -> bool {
        self.word_at(self.pos, word)
    }

    fn word_at(&self, i: usize, word: &str) -> bool {
        self.kind_at(i) == K::Identifier && self.text_at(i) == word
    }

    fn adjacent(&self, i: usize) -> bool {
        self.tokens.get(i + 1).is_some_and(|t| t.start == self.tokens[i].end)
    }

    /// Index just past the bracket matching the one at `i`.
    fn after_match(&self, i: usize) -> Option<usize> {
        self.matching.get(i).filter(|&&m| m != NONE).map(|&m| m as usize + 1)
    }

    fn bump(&mut self) -> Done {
        self.bump_as(self.cur(), Field::None)
    }

    fn bump_as(&mut self, kind: Kind, field: Field) -> Done {
        let token = self.tokens[self.pos.min(self.tokens.len() - 1)];
        if token.kind != K::Eof {
            self.pos += 1;
            self.events.push(Event::Token { kind, field, start: token.start, end: token.end });
        }
        self.events.len() as u32 - 1
    }

    /// Emits `count` adjacent tokens as one.
    fn bump_joined(&mut self, kind: Kind, count: usize, field: Field) {
        let (start, end) = (self.tokens[self.pos].start, self.tokens[self.pos + count - 1].end);
        self.pos += count;
        self.events.push(Event::Token { kind, field, start, end });
    }

    fn eat(&mut self, kind: Kind) -> bool {
        let found = self.at(kind);
        if found {
            self.bump();
        }
        found
    }

    fn eat_word(&mut self, word: &str) -> bool {
        let found = self.at_word(word);
        if found {
            self.bump_as(Kind::contextual(word).unwrap_or(K::Identifier), Field::None);
        }
        found
    }

    fn expect(&mut self, kind: Kind, message: &'static str) -> bool {
        self.eat(kind) || {
            self.error(message);
            false
        }
    }

    fn error(&mut self, message: &'static str) {
        let offset = self.tokens[self.pos.min(self.tokens.len() - 1)].start;
        if self.errors.last().is_none_or(|e| e.offset != offset) {
            self.errors.push(SyntaxError { offset, message });
        }
    }

    // ---- nodes ----

    fn start(&mut self) -> Mark {
        self.events.push(Event::Start { kind: K::Error, field: Field::None, forward: NONE });
        self.events.len() as u32 - 1
    }

    fn finish(&mut self, mark: Mark, kind: Kind) -> Done {
        if let Event::Start { kind: k, .. } = &mut self.events[mark as usize] {
            *k = kind;
        }
        self.events.push(Event::Finish);
        mark
    }

    fn finish_as(&mut self, mark: Mark, kind: Kind, field: Field) -> Done {
        let done = self.finish(mark, kind);
        self.set_field(done, field);
        done
    }

    fn set_field(&mut self, done: Done, field: Field) {
        match &mut self.events[done as usize] {
            Event::Start { field: f, .. } | Event::Token { field: f, .. } => *f = field,
            _ => {}
        }
    }

    /// Opens a node that will contain the finished node `done` as its first child.
    fn precede(&mut self, done: Done, field: Field) -> Mark {
        self.set_field(done, field);
        let event = self.events[done as usize];
        match event {
            Event::Token { .. } if done as usize == self.events.len() - 1 => {
                // Leaf expressions are plain token events; reopen in place.
                self.events[done as usize] = Event::Start { kind: K::Error, field: Field::None, forward: NONE };
                self.events.push(event);
                done
            }
            _ => {
                let mark = self.start();
                if let Event::Start { forward, .. } = &mut self.events[done as usize] {
                    *forward = mark;
                }
                mark
            }
        }
    }

    fn skip_token(&mut self, message: &'static str) {
        self.error(message);
        if self.at(K::Eof) {
            return;
        }
        let m = self.start();
        self.bump();
        self.finish(m, K::Error);
    }

    fn name(&mut self) {
        if self.at(K::Identifier) {
            self.bump_as(K::Identifier, Field::Name);
        } else {
            self.error("identifier expected");
        }
    }

    // ---- scanning without output ----

    /// Token index after the type starting at `i`.
    fn scan_type(&self, i: usize) -> Option<usize> {
        let mut i = self.scan_type_core(i)?;
        loop {
            match self.kind_at(i) {
                K::Question | K::Star => i += 1,
                K::LBracket => {
                    let mut j = i + 1;
                    while self.kind_at(j) == K::Comma {
                        j += 1;
                    }
                    if self.kind_at(j) != K::RBracket {
                        return Some(i);
                    }
                    i = j + 1;
                }
                _ => return Some(i),
            }
        }
    }

    fn scan_type_core(&self, mut i: usize) -> Option<usize> {
        match self.kind_at(i) {
            k if is_predefined(k) => Some(i + 1),
            K::KwRef => self.scan_type(i + 1 + usize::from(self.kind_at(i + 1) == K::KwReadonly)),
            K::LParen => {
                let mut j = i + 1;
                let mut count = 0;
                loop {
                    j = self.scan_type(j)?;
                    count += 1;
                    if self.kind_at(j) == K::Identifier {
                        j += 1;
                    }
                    match self.kind_at(j) {
                        K::Comma => j += 1,
                        K::RParen if count > 1 => return Some(j + 1),
                        _ => return None,
                    }
                }
            }
            K::KwDelegate if self.kind_at(i + 1) == K::Star => {
                let mut j = i + 2;
                if self.word_at(j, "managed") || self.word_at(j, "unmanaged") {
                    j += 1;
                }
                if self.kind_at(j) == K::LBracket {
                    j = self.after_match(j)?;
                }
                if self.kind_at(j) != K::Lt {
                    return None;
                }
                let mut depth = 0;
                loop {
                    match self.kind_at(j) {
                        K::Lt => depth += 1,
                        K::Gt => {
                            depth -= 1;
                            if depth == 0 {
                                return Some(j + 1);
                            }
                        }
                        K::Eof | K::Semi | K::LBrace => return None,
                        _ => {}
                    }
                    j += 1;
                }
            }
            K::Identifier => {
                if self.kind_at(i + 1) == K::ColonColon {
                    i += 2;
                }
                loop {
                    if self.kind_at(i) != K::Identifier {
                        return None;
                    }
                    i += 1;
                    if self.kind_at(i) == K::Lt {
                        i = self.scan_type_args(i)?;
                    }
                    if self.kind_at(i) != K::Dot || self.kind_at(i + 1) != K::Identifier {
                        return Some(i);
                    }
                    i += 1;
                }
            }
            _ => None,
        }
    }

    /// Token index after the `<...>` starting at `i`.
    fn scan_type_args(&self, i: usize) -> Option<usize> {
        let mut j = i + 1;
        loop {
            match self.kind_at(j) {
                K::Comma => j += 1,
                K::Gt => return Some(j + 1),
                K::LBracket => j = self.after_match(j)?,
                K::KwIn | K::KwOut => j += 1,
                _ => {
                    j = self.scan_type(j)?;
                    if !matches!(self.kind_at(j), K::Comma | K::Gt) {
                        return None;
                    }
                }
            }
        }
    }

    /// Whether `<` at `i` opens type arguments in an expression.
    fn generic_in_expression(&self, i: usize) -> bool {
        let Some(end) = self.scan_type_args(i) else { return false };
        matches!(
            self.kind_at(end),
            K::LParen
                | K::RParen
                | K::RBracket
                | K::RBrace
                | K::LBrace
                | K::Colon
                | K::Semi
                | K::Comma
                | K::Dot
                | K::Question
                | K::EqEq
                | K::BangEq
                | K::Pipe
                | K::Caret
                | K::AmpAmp
                | K::PipePipe
                | K::Amp
                | K::LBracket
                | K::FatArrow
                | K::InterpolationClose
                | K::Eof
        )
    }

    fn starts_expression(&self, i: usize) -> bool {
        let kind = self.kind_at(i);
        kind.is_literal()
            || is_predefined(kind) && kind != K::KwVoid
            || matches!(
                kind,
                K::Identifier
                    | K::This
                    | K::Base
                    | K::InterpolatedStart
                    | K::LParen
                    | K::LBracket
                    | K::Plus
                    | K::Minus
                    | K::Bang
                    | K::Tilde
                    | K::PlusPlus
                    | K::MinusMinus
                    | K::Amp
                    | K::Star
                    | K::Caret
                    | K::DotDot
                    | K::KwNew
                    | K::KwTypeof
                    | K::KwSizeof
                    | K::KwDefault
                    | K::KwChecked
                    | K::KwUnchecked
                    | K::KwDelegate
                    | K::KwStackalloc
                    | K::KwThrow
                    | K::KwRef
                    | K::KwStatic
            )
    }

    fn query_word(&self, i: usize) -> bool {
        self.in_query
            && self.kind_at(i) == K::Identifier
            && matches!(
                self.text_at(i),
                "select" | "where" | "orderby" | "group" | "join" | "let" | "on" | "equals" | "by" | "into" | "from" | "ascending" | "descending"
            )
    }

    fn pattern_word(&self, i: usize) -> bool {
        self.kind_at(i) == K::Identifier
            && matches!(self.text_at(i), "and" | "or" | "when")
            && !matches!(
                self.kind_at(i + 1),
                K::RParen | K::Comma | K::Semi | K::RBrace | K::RBracket | K::AmpAmp | K::PipePipe | K::FatArrow | K::Colon | K::Question
            )
    }

    // ---- types ----

    fn type_(&mut self, field: Field) -> Done {
        self.type_in(field, false)
    }

    /// `in_expression` restricts a trailing `?` to places where it cannot start a conditional.
    fn type_in(&mut self, field: Field, in_expression: bool) -> Done {
        if self.at(K::KwRef) {
            let m = self.start();
            self.bump();
            self.eat(K::KwReadonly);
            self.type_in(Field::Type, in_expression);
            return self.finish_as(m, K::RefType, field);
        }
        if self.scoped_at(self.pos) {
            let m = self.start();
            self.eat_word("scoped");
            self.type_in(Field::Type, in_expression);
            return self.finish_as(m, K::ScopedType, field);
        }
        let mut done = self.type_core();
        loop {
            match self.cur() {
                K::Question
                    if !in_expression
                        || self.nth(1) == K::LBracket && matches!(self.nth(2), K::RBracket | K::Comma)
                        || self.pattern_word(self.pos + 1)
                        || !(self.starts_expression(self.pos + 1)) =>
                {
                    let m = self.precede(done, Field::Type);
                    self.bump();
                    done = self.finish(m, K::NullableType);
                }
                K::Star if !in_expression || !self.starts_expression(self.pos + 1) => {
                    let m = self.precede(done, Field::Type);
                    self.bump();
                    done = self.finish(m, K::PointerType);
                }
                K::LBracket if matches!(self.nth(1), K::RBracket | K::Comma) => {
                    let m = self.precede(done, Field::Type);
                    while self.at(K::LBracket) && matches!(self.nth(1), K::RBracket | K::Comma) {
                        self.rank_specifier();
                    }
                    done = self.finish(m, K::ArrayType);
                }
                _ => break,
            }
        }
        self.set_field(done, field);
        done
    }

    /// `scoped` used as a modifier rather than as a type name.
    fn scoped_at(&self, i: usize) -> bool {
        self.word_at(i, "scoped")
            && (self.kind_at(i + 1) == K::KwRef
                || self.kind_at(i + 1) == K::Identifier && self.scan_type(i + 1).is_some_and(|e| self.kind_at(e) == K::Identifier))
    }

    fn rank_specifier(&mut self) {
        let m = self.start();
        self.bump();
        while !matches!(self.cur(), K::RBracket | K::Eof | K::Semi) {
            if !self.eat(K::Comma) {
                let before = self.pos;
                self.expression(Field::None);
                if self.pos == before {
                    break;
                }
            }
        }
        self.expect(K::RBracket, "']' expected");
        self.finish(m, K::ArrayRankSpecifier);
    }

    fn type_core(&mut self) -> Done {
        match self.cur() {
            k if is_predefined(k) => self.bump_as(K::PredefinedType, Field::None),
            K::LParen => {
                let m = self.start();
                self.bump();
                loop {
                    let e = self.start();
                    self.type_(Field::Type);
                    if self.at(K::Identifier) {
                        self.name();
                    }
                    self.finish(e, K::TupleElement);
                    if !self.eat(K::Comma) {
                        break;
                    }
                }
                self.expect(K::RParen, "')' expected");
                self.finish(m, K::TupleType)
            }
            K::KwDelegate => {
                let m = self.start();
                self.bump();
                self.expect(K::Star, "'*' expected");
                if self.at(K::Identifier) {
                    self.bump();
                }
                if self.at(K::LBracket) {
                    while !matches!(self.cur(), K::Lt | K::Eof | K::Semi) {
                        self.bump();
                    }
                }
                self.expect(K::Lt, "'<' expected");
                while !matches!(self.cur(), K::Gt | K::Eof | K::Semi) {
                    let p = self.start();
                    while matches!(self.cur(), K::KwIn | K::KwOut | K::KwRef | K::KwReadonly) {
                        self.bump_as(K::Modifier, Field::None);
                    }
                    self.type_(Field::Type);
                    self.finish(p, K::FunctionPointerParameter);
                    if !self.eat(K::Comma) {
                        break;
                    }
                }
                self.expect(K::Gt, "'>' expected");
                self.finish(m, K::FunctionPointerType)
            }
            K::Identifier => self.type_name(NONE as usize),
            _ => {
                self.error("type expected");
                let m = self.start();
                self.finish(m, K::Identifier)
            }
        }
    }

    /// A possibly qualified, possibly generic name. Stops before the dot at token `stop`.
    fn type_name(&mut self, stop: usize) -> Done {
        if self.at_word("var") && !matches!(self.nth(1), K::Dot | K::Lt | K::ColonColon) {
            return self.bump_as(K::ImplicitType, Field::None);
        }
        let mut done;
        if self.nth(1) == K::ColonColon {
            let m = self.start();
            self.bump_as(K::Identifier, Field::Alias);
            self.bump();
            self.simple_name(Field::Name, true);
            done = self.finish(m, K::AliasQualifiedName);
        } else {
            done = self.simple_name(Field::None, true);
        }
        while self.at(K::Dot) && self.pos != stop && self.nth(1) == K::Identifier {
            let m = self.precede(done, Field::Qualifier);
            self.bump();
            self.simple_name(Field::Name, true);
            done = self.finish(m, K::QualifiedName);
        }
        done
    }

    fn simple_name(&mut self, field: Field, in_type: bool) -> Done {
        if !self.at(K::Identifier) {
            self.error("identifier expected");
            let m = self.start();
            return self.finish_as(m, K::Identifier, field);
        }
        let generic = self.nth(1) == K::Lt && if in_type { self.scan_type_args(self.pos + 1).is_some() } else { self.generic_in_expression(self.pos + 1) };
        if !generic {
            return self.bump_as(K::Identifier, field);
        }
        let m = self.start();
        self.name();
        self.type_argument_list();
        self.finish_as(m, K::GenericName, field)
    }

    fn type_argument_list(&mut self) {
        let m = self.start();
        self.bump();
        while !matches!(self.cur(), K::Gt | K::Eof) {
            if !self.eat(K::Comma) {
                let before = self.pos;
                self.type_(Field::None);
                if self.pos == before {
                    break;
                }
            }
        }
        self.expect(K::Gt, "'>' expected");
        self.finish(m, K::TypeArgumentList);
    }

    // ---- compilation unit and declarations ----

    fn compilation_unit(&mut self) {
        let m = self.start();
        while !self.at(K::Eof) {
            let before = self.pos;
            if self.at(K::LBracket) && (self.word_at(self.pos + 1, "assembly") || self.word_at(self.pos + 1, "module")) && self.nth(2) == K::Colon {
                self.attribute_list();
            } else if self.using_or_extern_or_namespace() {
            } else if self.at_member_start() {
                self.member();
            } else {
                let g = self.start();
                self.statement(Field::None);
                self.finish(g, K::GlobalStatement);
            }
            if self.pos == before {
                self.skip_token("unexpected token");
            }
        }
        self.finish(m, K::CompilationUnit);
    }

    fn using_or_extern_or_namespace(&mut self) -> bool {
        if self.at(K::KwExtern) && self.word_at(self.pos + 1, "alias") {
            let m = self.start();
            self.bump();
            self.eat_word("alias");
            self.name();
            self.expect(K::Semi, "';' expected");
            self.finish(m, K::ExternAlias);
            return true;
        }
        if self.at(K::KwUsing) || self.at_word("global") && self.nth(1) == K::KwUsing {
            let i = self.pos + 1 + usize::from(!self.at(K::KwUsing));
            let directive = match self.kind_at(i) {
                K::KwStatic | K::KwUnsafe => true,
                K::Identifier if self.kind_at(i + 1) == K::Eq => true,
                K::LParen => false,
                _ => self.scan_type(i).is_none_or(|e| self.kind_at(e) != K::Identifier),
            };
            if directive {
                let m = self.start();
                self.eat_word("global");
                self.bump();
                self.eat(K::KwStatic);
                self.eat(K::KwUnsafe);
                if self.nth(1) == K::Eq {
                    self.name();
                    self.bump();
                }
                self.type_(Field::Type);
                self.expect(K::Semi, "';' expected");
                self.finish(m, K::UsingDirective);
                return true;
            }
            return false;
        }
        let mut i = self.pos;
        while self.kind_at(i) == K::LBracket {
            i = self.after_match(i).unwrap_or(i + 1);
        }
        if self.kind_at(i) == K::KwNamespace {
            let m = self.start();
            while self.at(K::LBracket) {
                self.attribute_list();
            }
            self.bump();
            let name = self.type_name(NONE as usize);
            self.set_field(name, Field::Name);
            if self.eat(K::Semi) {
                while !self.at(K::Eof) {
                    self.namespace_member();
                }
                self.finish(m, K::FileScopedNamespaceDeclaration);
            } else {
                let b = self.start();
                if self.expect(K::LBrace, "'{' expected") {
                    while !matches!(self.cur(), K::RBrace | K::Eof) {
                        self.namespace_member();
                    }
                    self.expect(K::RBrace, "'}' expected");
                }
                self.finish_as(b, K::DeclarationList, Field::Body);
                self.eat(K::Semi);
                self.finish(m, K::NamespaceDeclaration);
            }
            return true;
        }
        false
    }

    fn namespace_member(&mut self) {
        let before = self.pos;
        if !self.using_or_extern_or_namespace() {
            self.member();
        }
        if self.pos == before {
            self.skip_token("unexpected token");
        }
    }

    fn contextual_modifier(&self, i: usize) -> bool {
        if self.kind_at(i) != K::Identifier {
            return false;
        }
        let next = self.kind_at(i + 1);
        match self.text_at(i) {
            "partial" | "async" | "required" | "file" | "closed" | "safe" => {
                next == K::Identifier
                    && !matches!(self.kind_at(i + 2), K::Eq | K::Semi)
                    && !(self.kind_at(i + 2) == K::LBrace && self.text_at(i) != "partial" && self.text_at(i) != "file")
                    || is_predefined(next)
                    || is_modifier_keyword(next)
                    || matches!(next, K::KwClass | K::KwStruct | K::KwInterface | K::KwEnum | K::KwDelegate | K::KwEvent)
                    || next == K::LParen && self.after_match(i + 1).is_some_and(|e| matches!(self.kind_at(e), K::Identifier | K::LBracket | K::Question))
                    || next == K::Identifier && matches!(self.text_at(i), "required" | "partial")
            }
            _ => false,
        }
    }

    /// Whether the tokens after attributes and modifiers begin a type declaration.
    fn at_member_start(&self) -> bool {
        let mut i = self.pos;
        while self.kind_at(i) == K::LBracket {
            match self.after_match(i) {
                Some(e) => i = e,
                None => return false,
            }
        }
        while is_modifier_keyword(self.kind_at(i)) || self.contextual_modifier(i) {
            i += 1;
        }
        self.type_declaration_at(i)
    }

    fn type_declaration_at(&self, i: usize) -> bool {
        match self.kind_at(i) {
            K::KwClass | K::KwStruct | K::KwInterface | K::KwEnum => true,
            K::KwDelegate => match self.kind_at(i + 1) {
                K::LBrace | K::Star => false,
                K::LParen => self.after_match(i + 1).is_some_and(|e| self.kind_at(e) != K::LBrace),
                _ => true,
            },
            K::Identifier => match self.text_at(i) {
                "record" => {
                    matches!(self.kind_at(i + 1), K::KwClass | K::KwStruct)
                        || self.kind_at(i + 1) == K::Identifier && matches!(self.kind_at(i + 2), K::LParen | K::LBrace | K::Semi | K::Colon | K::Lt)
                }
                "union" => self.kind_at(i + 1) == K::Identifier && matches!(self.kind_at(i + 2), K::LParen | K::Lt),
                _ => false,
            },
            _ => false,
        }
    }

    fn attribute_list(&mut self) {
        let m = self.start();
        self.bump();
        if self.nth(1) == K::Colon && self.cur() != K::RBracket {
            let t = self.start();
            self.bump();
            self.bump();
            self.finish(t, K::AttributeTarget);
        }
        while !matches!(self.cur(), K::RBracket | K::Eof) {
            let a = self.start();
            let name = self.type_name(NONE as usize);
            self.set_field(name, Field::Name);
            if self.at(K::LParen) {
                let l = self.start();
                self.bump();
                while !matches!(self.cur(), K::RParen | K::Eof) {
                    let before = self.pos;
                    let arg = self.start();
                    if self.at(K::Identifier) && matches!(self.nth(1), K::Eq | K::Colon) {
                        self.name();
                        self.bump();
                    }
                    self.expression(Field::Expression);
                    self.finish(arg, K::AttributeArgument);
                    if !self.eat(K::Comma) || self.pos == before {
                        break;
                    }
                }
                self.expect(K::RParen, "')' expected");
                self.finish_as(l, K::AttributeArgumentList, Field::Arguments);
            }
            self.finish(a, K::Attribute);
            if !self.eat(K::Comma) {
                break;
            }
        }
        self.expect(K::RBracket, "']' expected");
        self.finish(m, K::AttributeList);
    }

    fn attributes_and_modifiers(&mut self) {
        while self.at(K::LBracket) {
            self.attribute_list();
        }
        while is_modifier_keyword(self.cur()) || self.contextual_modifier(self.pos) {
            if self.at(K::KwFixed) || self.at(K::KwRef) && self.nth(1) != K::KwStruct && self.nth(1) != K::Identifier || self.at(K::KwRef) && !self.ref_struct()
            {
                break;
            }
            self.bump_as(K::Modifier, Field::None);
        }
    }

    fn ref_struct(&self) -> bool {
        self.nth(1) == K::KwStruct || self.word_at(self.pos + 1, "partial") && self.nth(2) == K::KwStruct
    }

    fn member(&mut self) {
        let m = self.start();
        self.attributes_and_modifiers();
        if self.type_declaration_at(self.pos) {
            self.type_declaration(m);
            return;
        }
        if self.at_word("extension") && matches!(self.nth(1), K::LParen | K::Lt) {
            self.eat_word("extension");
            self.type_parameter_list();
            if self.at(K::LParen) {
                self.parameter_list();
            }
            self.constraints();
            self.declaration_list();
            self.finish(m, K::ExtensionDeclaration);
            return;
        }
        match self.cur() {
            K::KwEvent => {
                self.bump();
                let after_type = self.scan_type(self.pos);
                let ty = self.type_(Field::Type);
                let accessors = after_type.is_some_and(|mut i| {
                    while self.kind_at(i) == K::Identifier {
                        i += 1;
                        if self.kind_at(i) == K::Lt {
                            i = self.scan_type_args(i).unwrap_or(i);
                        }
                        if self.kind_at(i) == K::Dot {
                            i += 1;
                        }
                    }
                    self.kind_at(i) == K::LBrace
                });
                if accessors {
                    self.explicit_interface();
                    self.name();
                    self.accessor_list();
                    self.finish(m, K::EventDeclaration);
                } else {
                    self.field_like(m, ty, K::EventFieldDeclaration);
                }
                return;
            }
            K::Tilde => {
                self.bump();
                self.name();
                self.parameter_list();
                self.member_body();
                self.finish(m, K::DestructorDeclaration);
                return;
            }
            K::KwImplicit | K::KwExplicit => {
                self.bump();
                self.conversion_operator(m);
                return;
            }
            K::Identifier if self.nth(1) == K::LParen && !self.tuple_returning_method() => {
                self.name();
                self.parameter_list();
                if self.at(K::Colon) {
                    let i = self.start();
                    self.bump();
                    if !self.eat(K::This) {
                        self.expect(K::Base, "'this' or 'base' expected");
                    }
                    if self.at(K::LParen) {
                        self.argument_list();
                    }
                    self.finish_as(i, K::ConstructorInitializer, Field::Initializer);
                }
                self.member_body();
                self.finish(m, K::ConstructorDeclaration);
                return;
            }
            K::KwFixed => {
                self.bump_as(K::Modifier, Field::None);
            }
            _ => {}
        }
        if self.scan_type(self.pos).is_none() {
            // Not a member: keep attributes/modifiers, skip one token.
            if self.at(K::Eof) || self.at(K::RBrace) {
                self.error("member declaration expected");
            } else {
                self.error("member declaration expected");
                self.bump();
            }
            self.finish(m, K::Error);
            return;
        }
        let ty = self.type_(Field::Type);
        self.explicit_interface();
        match self.cur() {
            K::KwImplicit | K::KwExplicit => {
                self.bump();
                self.conversion_operator(m);
            }
            K::KwOperator => {
                self.bump();
                self.eat(K::KwChecked);
                self.operator_token();
                self.parameter_list();
                self.member_body();
                self.finish(m, K::OperatorDeclaration);
            }
            K::This => {
                self.bump();
                let p = self.start();
                self.parameters(K::LBracket, K::RBracket);
                self.finish_as(p, K::BracketedParameterList, Field::Parameters);
                self.property_body();
                self.finish(m, K::IndexerDeclaration);
            }
            K::Identifier => match self.nth(1) {
                K::LParen => self.method(m),
                K::Lt if self.scan_type_args(self.pos + 1).is_some_and(|e| self.kind_at(e) == K::LParen) => self.method(m),
                K::LBrace | K::FatArrow => {
                    self.name();
                    self.property_body();
                    self.finish(m, K::PropertyDeclaration);
                }
                _ => self.field_like(m, ty, K::FieldDeclaration),
            },
            _ => {
                self.error("member name expected");
                self.eat(K::Semi);
                self.finish(m, K::Error);
            }
        }
    }

    /// `partial (int, int) M()` style members where a contextual word precedes a tuple type.
    fn tuple_returning_method(&self) -> bool {
        self.contextual_modifier(self.pos)
    }

    fn conversion_operator(&mut self, m: Mark) {
        self.explicit_interface();
        self.expect(K::KwOperator, "'operator' expected");
        self.eat(K::KwChecked);
        self.type_(Field::Type);
        self.parameter_list();
        self.member_body();
        self.finish(m, K::ConversionOperatorDeclaration);
    }

    fn operator_token(&mut self) {
        match self.cur() {
            K::Gt => {
                let (kind, count) = self.right_angles();
                self.bump_joined(kind, count, Field::Operator);
            }
            K::BooleanLiteral => {
                let kind = if self.text_at(self.pos) == "true" { K::KwTrue } else { K::KwFalse };
                self.bump_as(kind, Field::Operator);
            }
            kind => {
                self.bump_as(kind, Field::Operator);
            }
        }
    }

    /// The operator formed by the `>` at the cursor and the tokens glued to it.
    fn right_angles(&self) -> (Kind, usize) {
        let mut count = 1;
        while count < 3 && self.adjacent(self.pos + count - 1) && self.nth(count) == K::Gt {
            count += 1;
        }
        let eq = self.adjacent(self.pos + count - 1) && matches!(self.nth(count), K::Eq | K::EqEq | K::FatArrow);
        // `>=` is only formed with a plain `=`; `a>==b` and generic `>=>` do not occur in expressions.
        let eq = eq && self.nth(count) == K::Eq;
        match (count, eq) {
            (1, false) => (K::Gt, 1),
            (1, true) => (K::GtEq, 2),
            (2, false) => (K::GtGt, 2),
            (2, true) => (K::GtGtEq, 3),
            (_, false) => (K::GtGtGt, 3),
            (_, true) => (K::GtGtGtEq, 4),
        }
    }

    fn explicit_interface(&mut self) {
        let mut i = self.pos;
        let mut last_dot = None;
        while self.kind_at(i) == K::Identifier {
            i += if self.kind_at(i + 1) == K::ColonColon { 2 } else { 1 };
            if self.kind_at(i) == K::Identifier && last_dot.is_none() && self.kind_at(i - 1) == K::ColonColon {
                i += 1;
            }
            if self.kind_at(i) == K::Lt {
                match self.scan_type_args(i) {
                    Some(e) => i = e,
                    None => break,
                }
            }
            if self.kind_at(i) != K::Dot {
                break;
            }
            last_dot = Some(i);
            i += 1;
        }
        if let Some(dot) = last_dot {
            let m = self.start();
            let name = self.type_name(dot);
            self.set_field(name, Field::Name);
            self.expect(K::Dot, "'.' expected");
            self.finish(m, K::ExplicitInterfaceSpecifier);
        }
    }

    fn method(&mut self, m: Mark) {
        self.name();
        self.type_parameter_list();
        self.parameter_list();
        self.constraints();
        self.member_body();
        self.finish(m, K::MethodDeclaration);
    }

    fn member_body(&mut self) {
        match self.cur() {
            K::LBrace => {
                self.block(Field::Body);
                self.eat(K::Semi);
            }
            K::FatArrow => {
                self.arrow_clause();
                self.expect(K::Semi, "';' expected");
            }
            _ => {
                self.expect(K::Semi, "';' expected");
            }
        }
    }

    fn arrow_clause(&mut self) {
        let m = self.start();
        self.bump();
        self.expression(Field::Expression);
        self.finish_as(m, K::ArrowExpressionClause, Field::Body);
    }

    fn property_body(&mut self) {
        if self.at(K::FatArrow) {
            self.arrow_clause();
            self.expect(K::Semi, "';' expected");
            return;
        }
        self.accessor_list();
        if self.eat(K::Eq) {
            self.expression(Field::Value);
            self.expect(K::Semi, "';' expected");
        }
    }

    fn accessor_list(&mut self) {
        let m = self.start();
        self.expect(K::LBrace, "'{' expected");
        while !matches!(self.cur(), K::RBrace | K::Eof) {
            let a = self.start();
            while self.at(K::LBracket) {
                self.attribute_list();
            }
            while is_modifier_keyword(self.cur()) {
                self.bump_as(K::Modifier, Field::None);
            }
            let kind = match self.text_at(self.pos) {
                "get" => K::KwGet,
                "set" => K::KwSet,
                "init" => K::KwInit,
                "add" => K::KwAdd,
                "remove" => K::KwRemove,
                _ => {
                    self.error("accessor expected");
                    if !self.at(K::RBrace) {
                        self.bump();
                    }
                    self.finish(a, K::Error);
                    continue;
                }
            };
            self.bump_as(kind, Field::Name);
            self.member_body();
            self.finish(a, K::AccessorDeclaration);
        }
        self.expect(K::RBrace, "'}' expected");
        self.finish_as(m, K::AccessorList, Field::Accessors);
    }

    fn field_like(&mut self, m: Mark, ty: Done, kind: Kind) {
        let v = self.precede(ty, Field::Type);
        self.variable_declarators();
        self.finish(v, K::VariableDeclaration);
        self.expect(K::Semi, "';' expected");
        self.finish(m, kind);
    }

    fn variable_declarators(&mut self) {
        loop {
            let d = self.start();
            self.name();
            if self.at(K::LBracket) {
                self.argument_list();
            }
            if self.eat(K::Eq) {
                self.variable_initializer(Field::Value);
            }
            self.finish(d, K::VariableDeclarator);
            if !self.eat(K::Comma) {
                break;
            }
        }
    }

    /// `type a = 1, b` as used by locals, `for`, `using` and `fixed`.
    fn variable_declaration(&mut self) {
        let v = self.start();
        self.type_(Field::Type);
        self.variable_declarators();
        self.finish(v, K::VariableDeclaration);
    }

    fn variable_initializer(&mut self, field: Field) {
        if self.at(K::LBrace) {
            self.initializer(field);
        } else {
            self.expression(field);
        }
    }

    fn type_declaration(&mut self, m: Mark) {
        let kind = match self.cur() {
            K::KwClass => K::ClassDeclaration,
            K::KwStruct => K::StructDeclaration,
            K::KwInterface => K::InterfaceDeclaration,
            K::KwEnum => {
                self.bump();
                self.name();
                self.base_list();
                let b = self.start();
                if self.expect(K::LBrace, "'{' expected") {
                    while !matches!(self.cur(), K::RBrace | K::Eof) {
                        let before = self.pos;
                        let e = self.start();
                        while self.at(K::LBracket) {
                            self.attribute_list();
                        }
                        self.name();
                        if self.eat(K::Eq) {
                            self.expression(Field::Value);
                        }
                        self.finish(e, K::EnumMemberDeclaration);
                        if !self.eat(K::Comma) || self.pos == before {
                            break;
                        }
                    }
                    self.expect(K::RBrace, "'}' expected");
                }
                self.finish_as(b, K::DeclarationList, Field::Body);
                self.eat(K::Semi);
                self.finish(m, K::EnumDeclaration);
                return;
            }
            K::KwDelegate => {
                self.bump();
                self.type_(Field::Type);
                self.name();
                self.type_parameter_list();
                self.parameter_list();
                self.constraints();
                self.expect(K::Semi, "';' expected");
                self.finish(m, K::DelegateDeclaration);
                return;
            }
            _ if self.at_word("record") => {
                self.eat_word("record");
                if matches!(self.cur(), K::KwClass | K::KwStruct) {
                    self.bump();
                }
                self.name();
                self.type_tail(m, K::RecordDeclaration);
                return;
            }
            _ => {
                self.eat_word("union");
                self.name();
                self.type_tail(m, K::UnionDeclaration);
                return;
            }
        };
        self.bump();
        self.name();
        self.type_tail(m, kind);
    }

    fn type_tail(&mut self, m: Mark, kind: Kind) {
        self.type_parameter_list();
        if self.at(K::LParen) {
            self.parameter_list();
        }
        self.base_list();
        self.constraints();
        if !self.eat(K::Semi) {
            self.declaration_list();
            self.eat(K::Semi);
        }
        self.finish(m, kind);
    }

    fn declaration_list(&mut self) {
        let b = self.start();
        if self.expect(K::LBrace, "'{' expected") {
            while !matches!(self.cur(), K::RBrace | K::Eof) {
                let before = self.pos;
                self.member();
                if self.pos == before {
                    self.skip_token("unexpected token");
                }
            }
            self.expect(K::RBrace, "'}' expected");
        }
        self.finish_as(b, K::DeclarationList, Field::Body);
    }

    fn base_list(&mut self) {
        if !self.at(K::Colon) {
            return;
        }
        let m = self.start();
        self.bump();
        loop {
            let t = self.type_(Field::None);
            if self.at(K::LParen) {
                let p = self.precede(t, Field::Type);
                self.argument_list();
                self.finish(p, K::PrimaryConstructorBaseType);
            }
            if !self.eat(K::Comma) {
                break;
            }
        }
        self.finish(m, K::BaseList);
    }

    fn type_parameter_list(&mut self) {
        if !self.at(K::Lt) {
            return;
        }
        let m = self.start();
        self.bump();
        while !matches!(self.cur(), K::Gt | K::Eof) {
            let before = self.pos;
            let p = self.start();
            while self.at(K::LBracket) {
                self.attribute_list();
            }
            if matches!(self.cur(), K::KwIn | K::KwOut) {
                self.bump_as(K::Modifier, Field::None);
            }
            self.name();
            self.finish(p, K::TypeParameter);
            if !self.eat(K::Comma) || self.pos == before {
                break;
            }
        }
        self.expect(K::Gt, "'>' expected");
        self.finish_as(m, K::TypeParameterList, Field::TypeParameters);
    }

    fn constraints(&mut self) {
        while self.at_word("where") {
            let m = self.start();
            self.eat_word("where");
            self.name();
            self.expect(K::Colon, "':' expected");
            loop {
                let c = self.start();
                let kind = match self.cur() {
                    K::KwClass => {
                        self.bump();
                        self.eat(K::Question);
                        K::ClassConstraint
                    }
                    K::KwStruct => {
                        self.bump();
                        K::StructConstraint
                    }
                    K::KwDefault => {
                        self.bump();
                        K::DefaultConstraint
                    }
                    K::KwNew => {
                        self.bump();
                        self.expect(K::LParen, "'(' expected");
                        self.expect(K::RParen, "')' expected");
                        K::NewConstraint
                    }
                    _ if self.at_word("allows") && self.nth(1) == K::KwRef => {
                        self.eat_word("allows");
                        self.bump();
                        self.expect(K::KwStruct, "'struct' expected");
                        K::AllowsRefStructConstraint
                    }
                    _ => {
                        self.type_(Field::Type);
                        K::TypeConstraint
                    }
                };
                self.finish(c, kind);
                if !self.eat(K::Comma) {
                    break;
                }
            }
            self.finish(m, K::TypeParameterConstraintsClause);
        }
    }

    fn parameter_list(&mut self) {
        let m = self.start();
        self.parameters(K::LParen, K::RParen);
        self.finish_as(m, K::ParameterList, Field::Parameters);
    }

    fn parameters(&mut self, open: Kind, close: Kind) {
        if !self.expect(open, "parameter list expected") {
            return;
        }
        while self.cur() != close && !matches!(self.cur(), K::Eof | K::LBrace | K::Semi) {
            let before = self.pos;
            let p = self.start();
            while self.at(K::LBracket) {
                self.attribute_list();
            }
            loop {
                let contextual = self.at_word("scoped")
                    && (self.nth(1) == K::KwRef
                        || matches!(self.nth(1), K::KwIn | K::KwOut)
                        || self.nth(1) == K::Identifier && !matches!(self.nth(2), K::Comma | K::RParen | K::Eq));
                if contextual || matches!(self.cur(), K::KwRef | K::KwOut | K::KwIn | K::KwParams | K::This | K::KwReadonly) {
                    self.bump_as(K::Modifier, Field::None);
                } else {
                    break;
                }
            }
            // `(a, b) =>`: an implicitly typed lambda parameter is a bare name.
            let bare = self.at(K::Identifier) && (self.nth(1) == close || matches!(self.nth(1), K::Comma | K::Eq));
            if self.at(K::KwParams) || self.word_at(self.pos, "__arglist") {
                self.bump_as(K::Identifier, Field::Name);
            } else if bare {
                self.name();
            } else {
                self.type_(Field::Type);
                if self.at(K::Identifier) {
                    self.name();
                }
            }
            if self.eat(K::Eq) {
                self.expression(Field::Value);
            }
            self.finish(p, K::Parameter);
            if !self.eat(K::Comma) || self.pos == before {
                break;
            }
        }
        self.expect(close, "closing bracket expected");
    }

    // ---- statements ----

    fn block(&mut self, field: Field) -> Done {
        let (no_lambda, in_query) = (std::mem::take(&mut self.no_lambda), std::mem::take(&mut self.in_query));
        let precedence = std::mem::replace(&mut self.constant_precedence, 3);
        let m = self.start();
        if self.expect(K::LBrace, "'{' expected") {
            while !matches!(self.cur(), K::RBrace | K::Eof) {
                let before = self.pos;
                self.statement(Field::None);
                if self.pos == before {
                    self.skip_token("unexpected token");
                }
            }
            self.expect(K::RBrace, "'}' expected");
        }
        (self.no_lambda, self.in_query) = (no_lambda, in_query);
        self.constant_precedence = precedence;
        self.finish_as(m, K::Block, field)
    }

    fn paren_expression_in(&mut self, field: Field) {
        self.expect(K::LParen, "'(' expected");
        self.expression(field);
        self.expect(K::RParen, "')' expected");
    }

    fn semi(&mut self) {
        self.expect(K::Semi, "';' expected");
    }

    fn statement(&mut self, field: Field) {
        let m = match self.cur() {
            K::LBrace => {
                self.block(field);
                return;
            }
            _ => self.start(),
        };
        let kind = self.statement_kind();
        self.finish_as(m, kind, field);
    }

    /// Whether `var (a, b) = ...` or `(int a, var b) = ...` style designations start here.
    fn at_var_deconstruction(&self) -> bool {
        self.at_word("var") && self.nth(1) == K::LParen && self.after_match(self.pos + 1).is_some_and(|e| matches!(self.kind_at(e), K::Eq | K::KwIn))
    }

    fn statement_kind(&mut self) -> Kind {
        match self.cur() {
            K::Semi => {
                self.bump();
                K::EmptyStatement
            }
            K::KwIf => {
                self.bump();
                self.paren_expression_in(Field::Condition);
                self.statement(Field::Consequence);
                if self.at(K::KwElse) {
                    let e = self.start();
                    self.bump();
                    self.statement(Field::Body);
                    self.finish_as(e, K::ElseClause, Field::Alternative);
                }
                K::IfStatement
            }
            K::KwWhile => {
                self.bump();
                self.paren_expression_in(Field::Condition);
                self.statement(Field::Body);
                K::WhileStatement
            }
            K::KwDo => {
                self.bump();
                self.statement(Field::Body);
                self.expect(K::KwWhile, "'while' expected");
                self.paren_expression_in(Field::Condition);
                self.semi();
                K::DoStatement
            }
            K::KwFor => {
                self.for_statement();
                K::ForStatement
            }
            K::KwForeach => {
                self.foreach_statement();
                K::ForeachStatement
            }
            K::KwSwitch => {
                self.bump();
                if self.at(K::LParen) && self.after_match(self.pos).is_some_and(|e| self.kind_at(e) == K::LBrace) && !self.tuple_at(self.pos) {
                    self.paren_expression_in(Field::Expression);
                } else {
                    self.expression(Field::Expression);
                }
                self.expect(K::LBrace, "'{' expected");
                while !matches!(self.cur(), K::RBrace | K::Eof) {
                    let before = self.pos;
                    self.switch_section();
                    if self.pos == before {
                        self.skip_token("unexpected token");
                    }
                }
                self.expect(K::RBrace, "'}' expected");
                K::SwitchStatement
            }
            K::KwBreak | K::KwContinue => {
                let kind = if self.at(K::KwBreak) { K::BreakStatement } else { K::ContinueStatement };
                self.bump();
                if self.at(K::Identifier) {
                    self.name();
                }
                self.semi();
                kind
            }
            K::KwGoto => {
                self.bump();
                if self.eat(K::KwCase) {
                    self.expression(Field::Expression);
                } else if !self.eat(K::KwDefault) {
                    self.name();
                }
                self.semi();
                K::GotoStatement
            }
            K::KwReturn | K::KwThrow => {
                let kind = if self.at(K::KwReturn) { K::ReturnStatement } else { K::ThrowStatement };
                self.bump();
                if !self.at(K::Semi) {
                    self.expression(Field::Expression);
                }
                self.semi();
                kind
            }
            K::KwTry => {
                self.bump();
                self.block(Field::Body);
                while self.at(K::KwCatch) {
                    let c = self.start();
                    self.bump();
                    if self.at(K::LParen) {
                        let d = self.start();
                        self.bump();
                        self.type_(Field::Type);
                        if self.at(K::Identifier) {
                            self.name();
                        }
                        self.expect(K::RParen, "')' expected");
                        self.finish(d, K::CatchDeclaration);
                    }
                    if self.at_word("when") {
                        let f = self.start();
                        self.eat_word("when");
                        self.paren_expression_in(Field::Condition);
                        self.finish(f, K::CatchFilterClause);
                    }
                    self.block(Field::Body);
                    self.finish(c, K::CatchClause);
                }
                if self.at(K::KwFinally) {
                    let f = self.start();
                    self.bump();
                    self.block(Field::Body);
                    self.finish(f, K::FinallyClause);
                }
                K::TryStatement
            }
            K::KwLock => {
                self.bump();
                self.paren_expression_in(Field::Expression);
                self.statement(Field::Body);
                K::LockStatement
            }
            K::KwFixed => {
                self.bump();
                self.expect(K::LParen, "'(' expected");
                self.variable_declaration();
                self.expect(K::RParen, "')' expected");
                self.statement(Field::Body);
                K::FixedStatement
            }
            K::KwUsing => self.using_statement(),
            K::KwChecked | K::KwUnchecked if self.nth(1) == K::LBrace => {
                self.bump();
                self.block(Field::Body);
                K::CheckedStatement
            }
            K::KwUnsafe if self.nth(1) == K::LBrace => {
                self.bump();
                self.block(Field::Body);
                K::UnsafeStatement
            }
            K::Identifier if self.nth(1) == K::Colon => {
                self.name();
                self.bump();
                self.statement(Field::Body);
                K::LabeledStatement
            }
            K::Identifier if self.at_word("yield") && matches!(self.nth(1), K::KwReturn | K::KwBreak) => {
                self.eat_word("yield");
                if self.eat(K::KwReturn) {
                    self.expression(Field::Expression);
                } else {
                    self.bump();
                }
                self.semi();
                K::YieldStatement
            }
            K::Identifier if self.at_word("await") && self.nth(1) == K::KwForeach => {
                self.eat_word("await");
                self.foreach_statement();
                K::ForeachStatement
            }
            K::Identifier if self.at_word("await") && self.nth(1) == K::KwUsing => {
                self.eat_word("await");
                self.using_statement()
            }
            _ => self.declaration_or_expression_statement(),
        }
    }

    fn for_statement(&mut self) {
        self.bump();
        self.expect(K::LParen, "'(' expected");
        if !self.at(K::Semi) {
            if self.at_local_declaration(self.pos) {
                self.variable_declaration();
            } else {
                self.expression_list(Field::Initializer);
            }
        }
        self.semi();
        if !self.at(K::Semi) {
            self.expression(Field::Condition);
        }
        self.semi();
        if !self.at(K::RParen) {
            self.expression_list(Field::Update);
        }
        self.expect(K::RParen, "')' expected");
        self.statement(Field::Body);
    }

    fn expression_list(&mut self, field: Field) {
        loop {
            self.expression(field);
            if !self.eat(K::Comma) {
                break;
            }
        }
    }

    fn foreach_statement(&mut self) {
        self.bump();
        self.expect(K::LParen, "'(' expected");
        let simple = self
            .scan_type(self.pos + usize::from(self.at_word("scoped") && self.nth(1) == K::KwRef))
            .is_some_and(|e| self.kind_at(e) == K::Identifier && self.kind_at(e + 1) == K::KwIn);
        if simple {
            self.type_(Field::Type);
            self.name();
        } else {
            self.expression(Field::Left);
        }
        self.expect(K::KwIn, "'in' expected");
        self.expression(Field::Expression);
        self.expect(K::RParen, "')' expected");
        self.statement(Field::Body);
    }

    fn using_statement(&mut self) -> Kind {
        self.bump();
        // `using (int A, int B) x = ...;` declares a tuple; `using (var a = b, c = d)` does not.
        let tuple = self.tuple_at(self.pos) && self.after_match(self.pos).is_some_and(|e| self.kind_at(e) == K::Identifier && self.kind_at(e + 1) == K::Eq);
        if self.at(K::LParen) && !tuple {
            self.bump();
            if self.at_local_declaration(self.pos) {
                self.variable_declaration();
            } else {
                self.expression(Field::Expression);
            }
            self.expect(K::RParen, "')' expected");
            self.statement(Field::Body);
            return K::UsingStatement;
        }
        self.variable_declaration();
        self.semi();
        K::LocalDeclarationStatement
    }

    fn at_local_declaration(&self, i: usize) -> bool {
        if self.word_at(i, "await") || self.kind_at(i) == K::KwRef && self.kind_at(i + 1) == K::KwStruct {
            return false;
        }
        let i = i + usize::from(self.scoped_at(i));
        let Some(e) = self.scan_type(i) else { return false };
        self.kind_at(e) == K::Identifier
            && (matches!(self.kind_at(e + 1), K::Eq | K::Semi | K::Comma | K::RParen | K::LBracket | K::KwIn | K::Eof | K::RBrace)
                || !matches!(self.text_at(e), "with" | "and" | "or" | "is" | "as")
                    && matches!(self.kind_at(e + 1), K::Identifier | K::KwIf | K::KwReturn | K::KwVoid | K::KwFor))
    }

    fn local_function_at(&self, i: usize) -> bool {
        if self.word_at(i, "await") {
            return false;
        }
        let Some(e) = self.scan_type(i) else { return false };
        self.kind_at(e) == K::Identifier
            && match self.kind_at(e + 1) {
                K::LParen => true,
                K::Lt => self.scan_type_args(e + 1).is_some_and(|a| self.kind_at(a) == K::LParen),
                _ => false,
            }
    }

    fn declaration_or_expression_statement(&mut self) -> Kind {
        // Attributes and modifiers only precede local functions and constants.
        let mut i = self.pos;
        while self.kind_at(i) == K::LBracket {
            match self.after_match(i) {
                Some(e) if self.kind_at(e) != K::Dot && self.kind_at(e) != K::Semi => i = e,
                _ => break,
            }
        }
        let attributes_end = i;
        while matches!(self.kind_at(i), K::KwStatic | K::KwUnsafe | K::KwExtern | K::KwConst)
            || is_modifier_keyword(self.kind_at(i)) && !matches!(self.kind_at(i), K::KwRef | K::KwNew | K::KwFixed)
            || self.word_at(i, "async") && self.contextual_modifier(i)
        {
            i += 1;
        }
        if self.local_function_at(i) {
            while self.pos < attributes_end {
                self.attribute_list();
            }
            while self.pos < i {
                self.bump_as(K::Modifier, Field::None);
            }
            self.type_(Field::Type);
            self.name();
            self.type_parameter_list();
            self.parameter_list();
            self.constraints();
            self.member_body();
            return K::LocalFunctionStatement;
        }
        if self.at(K::KwConst) || i > attributes_end && self.at_local_declaration(i) || self.at_local_declaration(self.pos) {
            while self.pos < i && !self.at(K::LBracket) {
                self.bump_as(K::Modifier, Field::None);
            }
            self.variable_declaration();
            self.semi();
            return K::LocalDeclarationStatement;
        }
        let before = self.pos;
        self.expression(Field::Expression);
        if self.pos == before {
            // Nothing parsed: let the caller's progress check skip the token.
            if self.at(K::RBrace) || self.at(K::Eof) {
                self.error("statement expected");
            } else {
                self.error("statement expected");
                self.bump();
            }
            return K::Error;
        }
        self.semi();
        K::ExpressionStatement
    }

    fn switch_section(&mut self) {
        let m = self.start();
        let start = self.pos;
        loop {
            match self.cur() {
                K::KwCase => {
                    let l = self.start();
                    self.bump();
                    self.pattern(Field::Pattern);
                    self.when_clause();
                    self.expect(K::Colon, "':' expected");
                    self.finish(l, K::CaseLabel);
                }
                K::KwDefault if self.nth(1) == K::Colon => {
                    let l = self.start();
                    self.bump();
                    self.bump();
                    self.finish(l, K::DefaultLabel);
                }
                _ => break,
            }
        }
        if self.pos == start {
            self.error("'case' or 'default' expected");
        }
        while !matches!(self.cur(), K::RBrace | K::Eof | K::KwCase) && !(self.at(K::KwDefault) && self.nth(1) == K::Colon) {
            let before = self.pos;
            self.statement(Field::None);
            if self.pos == before {
                break;
            }
        }
        self.finish(m, K::SwitchSection);
    }

    fn when_clause(&mut self) {
        if self.at_word("when") {
            let m = self.start();
            self.eat_word("when");
            self.expression(Field::Condition);
            self.finish(m, K::WhenClause);
        }
    }

    // ---- patterns ----

    fn pattern(&mut self, field: Field) -> Done {
        let mut left = self.and_pattern();
        while self.at_word("or") {
            let m = self.precede(left, Field::Left);
            self.bump_as(K::KwOr, Field::Operator);
            let right = self.and_pattern();
            self.set_field(right, Field::Right);
            left = self.finish(m, K::OrPattern);
        }
        self.set_field(left, field);
        left
    }

    fn and_pattern(&mut self) -> Done {
        let mut left = self.unary_pattern();
        while self.at_word("and") {
            let m = self.precede(left, Field::Left);
            self.bump_as(K::KwAnd, Field::Operator);
            let right = self.unary_pattern();
            self.set_field(right, Field::Right);
            left = self.finish(m, K::AndPattern);
        }
        left
    }

    fn unary_pattern(&mut self) -> Done {
        let negated = self.at_word("not")
            && !matches!(self.nth(1), K::RParen | K::Comma | K::Semi | K::RBrace | K::RBracket | K::FatArrow | K::Colon | K::Dot | K::AmpAmp | K::PipePipe);
        if negated {
            let m = self.start();
            self.bump_as(K::KwNot, Field::Operator);
            let inner = self.unary_pattern();
            self.set_field(inner, Field::Pattern);
            return self.finish(m, K::NegatedPattern);
        }
        self.primary_pattern()
    }

    fn designation(&mut self) {
        if self.at(K::LParen) {
            let m = self.start();
            self.bump();
            while !matches!(self.cur(), K::RParen | K::Eof) {
                let before = self.pos;
                self.designation();
                if !self.eat(K::Comma) || self.pos == before {
                    break;
                }
            }
            self.expect(K::RParen, "')' expected");
            self.finish_as(m, K::ParenthesizedDesignation, Field::Designation);
        } else if self.at_word("_") {
            self.bump_as(K::Discard, Field::Designation);
        } else {
            self.name();
        }
    }

    fn at_designation(&self) -> bool {
        self.at(K::Identifier) && !self.pattern_word(self.pos) && !self.query_word(self.pos)
    }

    fn primary_pattern(&mut self) -> Done {
        match self.cur() {
            K::Lt | K::LtEq | K::Gt => {
                let m = self.start();
                self.operator_token();
                self.binary(11, Field::Expression);
                return self.finish(m, K::RelationalPattern);
            }
            K::EqEq | K::BangEq => {
                let m = self.start();
                self.operator_token();
                self.binary(11, Field::Expression);
                return self.finish(m, K::RelationalPattern);
            }
            K::DotDot => {
                let m = self.start();
                self.bump();
                if !matches!(self.cur(), K::Comma | K::RBracket) {
                    self.pattern(Field::Pattern);
                }
                return self.finish(m, K::SlicePattern);
            }
            K::LBracket => {
                let m = self.start();
                self.bump();
                while !matches!(self.cur(), K::RBracket | K::Eof) {
                    let before = self.pos;
                    self.pattern(Field::None);
                    if !self.eat(K::Comma) || self.pos == before {
                        break;
                    }
                }
                self.expect(K::RBracket, "']' expected");
                if self.at_designation() {
                    self.designation();
                }
                return self.finish(m, K::ListPattern);
            }
            K::LBrace => {
                let m = self.start();
                return self.recursive_pattern(m);
            }
            K::Identifier
                if self.at_word("_") && !matches!(self.nth(1), K::Dot | K::LParen) && (self.nth(1) != K::Identifier || self.pattern_word(self.pos + 1)) =>
            {
                return self.bump_as(K::DiscardPattern, Field::None);
            }
            K::Identifier if self.at_word("var") && matches!(self.nth(1), K::Identifier | K::LParen) && !self.pattern_word(self.pos + 1) => {
                let m = self.start();
                self.bump_as(K::ImplicitType, Field::Type);
                self.designation();
                return self.finish(m, K::VarPattern);
            }
            K::LParen => {
                if !self.cast_at(self.pos) && !self.constant_parens(self.pos) {
                    let after = self.after_match(self.pos).unwrap_or(self.pos);
                    let positional = self.positional_at(self.pos)
                        || self.kind_at(after) == K::LBrace
                        || self.kind_at(after) == K::Identifier && !self.pattern_word(after) && !self.query_word(after);
                    let m = self.start();
                    if positional {
                        return self.recursive_pattern(m);
                    }
                    self.bump();
                    self.pattern(Field::Pattern);
                    self.expect(K::RParen, "')' expected");
                    return self.finish(m, K::ParenthesizedPattern);
                }
            }
            _ => {}
        }
        if let Some(end) = self.scan_type(self.pos) {
            // A `?` or `*` swallowed by the scan may belong to an enclosing expression.
            let mut end = end;
            while matches!(self.kind_at(end - 1), K::Question | K::Star) && self.starts_expression(end) && !self.pattern_word(end) {
                end -= 1;
            }
            let next = self.kind_at(end);
            let call = next == K::LParen && self.text_at(end - 1) == "nameof";
            if (next == K::LBrace || next == K::LParen && !call) && self.kind_at(end - 1) != K::Question {
                let m = self.start();
                self.type_in(Field::Type, true);
                return self.recursive_pattern(m);
            }
            if next == K::Identifier && !self.pattern_word(end) && !self.query_word(end) {
                let m = self.start();
                self.type_in(Field::Type, true);
                self.designation();
                return self.finish(m, K::DeclarationPattern);
            }
            let last = self.kind_at(end - 1);
            let name_like = last == K::Identifier && self.cur() != K::LParen;
            if !name_like && next != K::Dot {
                let m = self.start();
                self.type_in(Field::Type, true);
                return self.finish(m, K::TypePattern);
            }
        }
        let m = self.start();
        self.binary(self.constant_precedence, Field::Expression);
        self.finish(m, K::ConstantPattern)
    }

    /// `(` at `i` wraps a constant expression such as `(A | B)`.
    fn constant_parens(&self, i: usize) -> bool {
        let Some(end) = self.after_match(i) else { return false };
        let mut j = i + 1;
        while j < end - 1 {
            match self.kind_at(j) {
                K::LParen | K::LBracket | K::LBrace => {
                    j = self.after_match(j).unwrap_or(j + 1);
                    continue;
                }
                K::Pipe | K::Amp | K::Caret | K::Plus | K::Slash | K::Percent | K::LtLt => return true,
                K::Minus | K::Star if j > i + 1 && self.kind_at(j - 1).is_literal() => return true,
                _ => {}
            }
            j += 1;
        }
        matches!(self.kind_at(end), K::Pipe | K::Amp | K::Plus | K::Minus | K::Star | K::Slash | K::Percent)
    }

    /// `(` at `i` opens a positional pattern rather than a parenthesized one.
    fn positional_at(&self, i: usize) -> bool {
        let Some(end) = self.after_match(i) else { return false };
        if end == i + 2 || self.kind_at(i + 1) == K::Identifier && self.kind_at(i + 2) == K::Colon {
            return true;
        }
        let mut j = i + 1;
        let mut angle = 0i32;
        while j < end - 1 {
            match self.kind_at(j) {
                K::LParen | K::LBracket | K::LBrace => {
                    j = self.after_match(j).unwrap_or(j + 1);
                    continue;
                }
                K::Lt if self.scan_type_args(j).is_some() => angle += 1,
                K::Gt if angle > 0 => angle -= 1,
                K::Comma if angle == 0 => return true,
                _ => {}
            }
            j += 1;
        }
        false
    }

    fn recursive_pattern(&mut self, m: Mark) -> Done {
        if self.at(K::LParen) {
            let p = self.start();
            self.subpatterns(K::RParen);
            self.finish(p, K::PositionalPatternClause);
        }
        if self.at(K::LBrace) {
            let p = self.start();
            self.subpatterns(K::RBrace);
            self.finish(p, K::PropertyPatternClause);
        }
        if self.at_designation() {
            self.designation();
        }
        self.finish(m, K::RecursivePattern)
    }

    fn subpatterns(&mut self, close: Kind) {
        let saved = std::mem::replace(&mut self.constant_precedence, 3);
        self.bump();
        while self.cur() != close && !self.at(K::Eof) {
            let before = self.pos;
            let s = self.start();
            // `Name:` or `A.B:`.
            let mut i = self.pos;
            while self.kind_at(i) == K::Identifier && self.kind_at(i + 1) == K::Dot {
                i += 2;
            }
            if self.kind_at(i) == K::Identifier && self.kind_at(i + 1) == K::Colon {
                let mut name = self.bump_as(K::Identifier, Field::None);
                while self.at(K::Dot) {
                    let q = self.precede(name, Field::Expression);
                    self.bump();
                    self.name();
                    name = self.finish(q, K::MemberAccessExpression);
                }
                self.set_field(name, Field::Name);
                self.bump();
            }
            self.pattern(Field::Pattern);
            self.finish(s, K::Subpattern);
            if !self.eat(K::Comma) || self.pos == before {
                break;
            }
        }
        self.constant_precedence = saved;
        self.expect(close, "closing bracket expected");
    }

    // ---- expressions ----

    fn expression(&mut self, field: Field) -> Done {
        if let Some(done) = self.lambda_or_query() {
            self.set_field(done, field);
            return done;
        }
        match self.cur() {
            K::KwThrow => {
                let m = self.start();
                self.bump();
                self.expression(Field::Expression);
                return self.finish_as(m, K::ThrowExpression, field);
            }
            K::KwRef => {
                let m = self.start();
                self.bump();
                self.expression(Field::Expression);
                return self.finish_as(m, K::RefExpression, field);
            }
            _ => {}
        }
        let mut done = self.binary(3, Field::None);
        if self.at(K::Question) {
            let m = self.precede(done, Field::Condition);
            self.bump();
            let no_lambda = std::mem::take(&mut self.no_lambda);
            self.expression(Field::Consequence);
            self.no_lambda = no_lambda;
            self.expect(K::Colon, "':' expected");
            self.expression(Field::Alternative);
            done = self.finish(m, K::ConditionalExpression);
        } else {
            let (kind, count) = if self.at(K::Gt) { self.right_angles() } else { (self.cur(), 1) };
            if is_assignment(kind) {
                let m = self.precede(done, Field::Left);
                self.bump_joined(kind, count, Field::Operator);
                self.variable_initializer(Field::Right);
                done = self.finish(m, K::AssignmentExpression);
            }
        }
        self.set_field(done, field);
        done
    }

    fn binary(&mut self, min: u8, field: Field) -> Done {
        let mut left = self.switch_with_range();
        loop {
            let (kind, count) = if self.at(K::Gt) { self.right_angles() } else { (self.cur(), 1) };
            let precedence = binary_precedence(kind);
            if precedence == 0 || precedence < min {
                break;
            }
            match kind {
                K::KwIs => left = self.is_expression(left),
                K::KwAs => {
                    let m = self.precede(left, Field::Expression);
                    self.bump_as(K::KwAs, Field::Operator);
                    self.type_in(Field::Type, true);
                    left = self.finish(m, K::AsExpression);
                }
                _ => {
                    let m = self.precede(left, Field::Left);
                    self.bump_joined(kind, count, Field::Operator);
                    // `??` is right associative and accepts `throw` and lambdas on the right.
                    if kind == K::QuestionQuestion {
                        if self.at(K::KwThrow) {
                            let t = self.start();
                            self.bump();
                            self.expression(Field::Expression);
                            self.finish_as(t, K::ThrowExpression, Field::Right);
                        } else if let Some(lambda) = self.lambda_or_query() {
                            self.set_field(lambda, Field::Right);
                        } else {
                            self.binary(precedence, Field::Right);
                        }
                    } else if let Some(query) = if self.at_word("from") { self.lambda_or_query() } else { None } {
                        // The compiler takes this and warns about the missing parentheses.
                        self.set_field(query, Field::Right);
                    } else {
                        self.binary(precedence + 1, Field::Right);
                    }
                    left = self.finish(m, K::BinaryExpression);
                }
            }
        }
        self.set_field(left, field);
        left
    }

    fn is_expression(&mut self, left: Done) -> Done {
        let m = self.precede(left, Field::Expression);
        self.bump_as(K::KwIs, Field::Operator);
        if let Some(mut end) = self.scan_type(self.pos).filter(|_| !self.at(K::LParen) && !self.at_word("not") && !self.at_word("_")) {
            while matches!(self.kind_at(end - 1), K::Question | K::Star) && self.starts_expression(end) && !self.pattern_word(end) {
                end -= 1;
            }
            let plain = match self.kind_at(end) {
                K::Identifier => self.query_word(end) || self.word_at(end, "when") && self.pattern_word(end),
                K::LBrace | K::LParen | K::Dot => false,
                k => !matches!(k, K::Plus | K::Minus | K::Slash | K::Percent | K::LtLt),
            };
            if plain {
                self.type_in(Field::Type, true);
                return self.finish(m, K::IsExpression);
            }
        }
        let saved = std::mem::replace(&mut self.constant_precedence, 11);
        self.pattern(Field::Pattern);
        self.constant_precedence = saved;
        self.finish(m, K::IsPatternExpression)
    }

    /// Range, `switch` and `with` bind tighter than multiplication and looser than unary.
    fn switch_with_range(&mut self) -> Done {
        let mut done = if self.at(K::DotDot) {
            let m = self.start();
            self.bump_as(K::DotDot, Field::Operator);
            if self.starts_expression(self.pos) {
                let right = self.unary();
                self.set_field(right, Field::Right);
            }
            self.finish(m, K::RangeExpression)
        } else {
            let left = self.unary();
            if self.at(K::DotDot) {
                let m = self.precede(left, Field::Left);
                self.bump_as(K::DotDot, Field::Operator);
                if self.starts_expression(self.pos) {
                    let right = self.unary();
                    self.set_field(right, Field::Right);
                }
                self.finish(m, K::RangeExpression)
            } else {
                left
            }
        };
        loop {
            if self.at(K::KwSwitch) && self.nth(1) == K::LBrace {
                let m = self.precede(done, Field::Expression);
                self.bump();
                self.bump();
                let saved = (std::mem::take(&mut self.no_lambda), std::mem::take(&mut self.in_query), std::mem::replace(&mut self.constant_precedence, 3));
                while !matches!(self.cur(), K::RBrace | K::Eof) {
                    let before = self.pos;
                    let a = self.start();
                    self.pattern(Field::Pattern);
                    if self.at_word("when") {
                        let w = self.start();
                        self.eat_word("when");
                        self.no_lambda = true;
                        self.expression(Field::Condition);
                        self.no_lambda = false;
                        self.finish(w, K::WhenClause);
                    }
                    self.expect(K::FatArrow, "'=>' expected");
                    self.expression(Field::Expression);
                    self.finish(a, K::SwitchExpressionArm);
                    if !self.eat(K::Comma) || self.pos == before {
                        break;
                    }
                }
                self.expect(K::RBrace, "'}' expected");
                (self.no_lambda, self.in_query, self.constant_precedence) = saved;
                done = self.finish(m, K::SwitchExpression);
            } else if self.at_word("with") && self.nth(1) == K::LBrace {
                let m = self.precede(done, Field::Expression);
                self.eat_word("with");
                self.initializer(Field::Initializer);
                done = self.finish(m, K::WithExpression);
            } else {
                return done;
            }
        }
    }

    fn unary(&mut self) -> Done {
        match self.cur() {
            K::Plus | K::Minus | K::Bang | K::Tilde | K::PlusPlus | K::MinusMinus | K::Amp | K::Star | K::Caret => {
                let m = self.start();
                self.bump_as(self.cur(), Field::Operator);
                let inner = self.unary();
                self.set_field(inner, Field::Expression);
                self.finish(m, K::PrefixUnaryExpression)
            }
            K::LParen if self.cast_at(self.pos) => {
                let m = self.start();
                self.bump();
                self.type_(Field::Type);
                self.expect(K::RParen, "')' expected");
                let inner = match self.lambda_or_query() {
                    Some(lambda) => lambda,
                    None => self.unary(),
                };
                self.set_field(inner, Field::Expression);
                self.finish(m, K::CastExpression)
            }
            K::Identifier if self.at_word("await") && self.await_at() => {
                let m = self.start();
                self.eat_word("await");
                let inner = self.unary();
                self.set_field(inner, Field::Expression);
                self.finish(m, K::AwaitExpression)
            }
            _ => self.postfix(),
        }
    }

    fn await_at(&self) -> bool {
        let next = self.nth(1);
        (next.is_literal()
            || is_predefined(next)
            || matches!(
                next,
                K::Identifier
                    | K::This
                    | K::Base
                    | K::LParen
                    | K::KwNew
                    | K::KwTypeof
                    | K::KwDefault
                    | K::InterpolatedStart
                    | K::Bang
                    | K::KwChecked
                    | K::KwUnchecked
            ))
            && !self.word_at(self.pos + 1, "with")
            && !self.pattern_word(self.pos + 1)
    }

    /// Whether `(` at `i` begins a cast.
    fn cast_at(&self, i: usize) -> bool {
        let Some(end) = self.scan_type(i + 1) else { return false };
        if self.kind_at(end) != K::RParen {
            return false;
        }
        let next = self.kind_at(end + 1);
        let last = self.kind_at(end - 1);
        let certain = is_predefined(last) || matches!(last, K::Question | K::RBracket | K::Star | K::Gt);
        if certain {
            return self.starts_expression(end + 1);
        }
        if self.query_word(end + 1) || self.pattern_word(end + 1) {
            return false;
        }
        if next == K::Identifier {
            return !(self.word_at(end + 1, "with") && self.kind_at(end + 2) == K::LBrace);
        }
        next.is_literal()
            || is_predefined(next)
            || matches!(
                next,
                K::LParen
                    | K::Tilde
                    | K::Bang
                    | K::This
                    | K::Base
                    | K::InterpolatedStart
                    | K::KwNew
                    | K::KwTypeof
                    | K::KwSizeof
                    | K::KwDefault
                    | K::KwChecked
                    | K::KwUnchecked
                    | K::KwDelegate
                    | K::KwStackalloc
                    | K::KwStatic
            )
    }

    /// `(` at `i` opens a tuple expression.
    fn tuple_at(&self, i: usize) -> bool {
        self.positional_at(i) && self.after_match(i) != Some(i + 2)
    }

    fn lambda_or_query(&mut self) -> Option<Done> {
        if self.at_word("from") && self.nth(1) != K::Dot {
            let mut i = self.pos + 1;
            if self.kind_at(i + 1) != K::KwIn {
                i = self.scan_type(i).unwrap_or(i);
            }
            if self.kind_at(i) == K::Identifier && self.kind_at(i + 1) == K::KwIn {
                return Some(self.query());
            }
        }
        if self.no_lambda {
            return None;
        }
        // [attributes] static/async modifiers, optional return type, parameters, `=>`.
        let mut i = self.pos;
        while self.kind_at(i) == K::LBracket {
            let end = self.after_match(i)?;
            if !matches!(self.kind_at(end), K::LParen | K::LBracket | K::KwStatic | K::Identifier) && !is_predefined(self.kind_at(end)) {
                return None;
            }
            i = end;
        }
        let attributes_end = i;
        while self.kind_at(i) == K::KwStatic
            || self.word_at(i, "async")
                && (matches!(self.kind_at(i + 1), K::Identifier | K::LParen | K::KwStatic | K::KwDelegate) || is_predefined(self.kind_at(i + 1)))
        {
            i += 1;
        }
        let modifiers_end = i;
        if self.kind_at(i) == K::KwDelegate && self.kind_at(i + 1) != K::Star {
            let m = self.start();
            self.lambda_head(attributes_end, modifiers_end);
            self.bump();
            if self.at(K::LParen) {
                self.parameter_list();
            }
            self.block(Field::Body);
            return Some(self.finish(m, K::AnonymousMethodExpression));
        }
        let arrow_after_parens = |i: usize| self.kind_at(i) == K::LParen && self.after_match(i).is_some_and(|e| self.kind_at(e) == K::FatArrow);
        let (typed, single) = if self.kind_at(i) == K::Identifier && self.kind_at(i + 1) == K::FatArrow {
            (false, true)
        } else if arrow_after_parens(i) {
            (false, false)
        } else if (self.kind_at(i) == K::Identifier || is_predefined(self.kind_at(i)) || self.kind_at(i) == K::LParen || self.kind_at(i) == K::KwRef)
            && self.scan_type(i).is_some_and(|e| self.kind_at(e - 1) != K::Question && arrow_after_parens(e))
        {
            (true, false)
        } else {
            return None;
        };
        let m = self.start();
        self.lambda_head(attributes_end, modifiers_end);
        if typed {
            self.type_(Field::Type);
        }
        if single {
            let p = self.start();
            self.name();
            self.finish_as(p, K::Parameter, Field::Parameters);
        } else {
            self.parameter_list();
        }
        self.expect(K::FatArrow, "'=>' expected");
        if self.at(K::LBrace) {
            self.block(Field::Body);
        } else {
            let in_query = self.in_query;
            self.expression(Field::Body);
            self.in_query = in_query;
        }
        Some(self.finish(m, K::LambdaExpression))
    }

    fn lambda_head(&mut self, attributes_end: usize, modifiers_end: usize) {
        while self.pos < attributes_end {
            let before = self.pos;
            self.attribute_list();
            if self.pos == before {
                break;
            }
        }
        while self.pos < modifiers_end {
            self.bump_as(K::Modifier, Field::None);
        }
    }

    fn query(&mut self) -> Done {
        let saved = (std::mem::replace(&mut self.in_query, true), self.no_lambda);
        let m = self.start();
        self.query_body();
        (self.in_query, self.no_lambda) = saved;
        self.finish(m, K::QueryExpression)
    }

    fn query_body(&mut self) {
        loop {
            let m = self.start();
            match self.text_at(self.pos) {
                "from" => {
                    self.eat_word("from");
                    if self.nth(1) != K::KwIn {
                        self.type_(Field::Type);
                    }
                    self.name();
                    self.expect(K::KwIn, "'in' expected");
                    self.expression(Field::Expression);
                    self.finish(m, K::FromClause);
                }
                "let" => {
                    self.eat_word("let");
                    self.name();
                    self.expect(K::Eq, "'=' expected");
                    self.expression(Field::Expression);
                    self.finish(m, K::LetClause);
                }
                "where" => {
                    self.eat_word("where");
                    self.expression(Field::Condition);
                    self.finish(m, K::WhereClause);
                }
                "join" => {
                    self.eat_word("join");
                    if self.nth(1) != K::KwIn {
                        self.type_(Field::Type);
                    }
                    self.name();
                    self.expect(K::KwIn, "'in' expected");
                    self.expression(Field::Expression);
                    self.eat_word("on");
                    self.expression(Field::Left);
                    self.eat_word("equals");
                    self.expression(Field::Right);
                    if self.at_word("into") {
                        let i = self.start();
                        self.eat_word("into");
                        self.name();
                        self.finish(i, K::JoinIntoClause);
                    }
                    self.finish(m, K::JoinClause);
                }
                "orderby" => {
                    self.eat_word("orderby");
                    loop {
                        let o = self.start();
                        self.expression(Field::Expression);
                        if !self.eat_word("ascending") {
                            self.eat_word("descending");
                        }
                        self.finish(o, K::Ordering);
                        if !self.eat(K::Comma) {
                            break;
                        }
                    }
                    self.finish(m, K::OrderByClause);
                }
                "select" | "group" => {
                    if self.eat_word("select") {
                        self.expression(Field::Expression);
                        self.finish(m, K::SelectClause);
                    } else {
                        self.eat_word("group");
                        self.expression(Field::Expression);
                        self.eat_word("by");
                        self.expression(Field::Key);
                        self.finish(m, K::GroupClause);
                    }
                    if self.at_word("into") {
                        let c = self.start();
                        self.eat_word("into");
                        self.name();
                        self.query_body();
                        self.finish(c, K::QueryContinuation);
                    }
                    return;
                }
                _ => {
                    self.error("query clause expected");
                    self.events[m as usize] = Event::Dead;
                    return;
                }
            }
        }
    }

    fn argument_list(&mut self) {
        let (close, kind) = if self.at(K::LBracket) { (K::RBracket, K::BracketedArgumentList) } else { (K::RParen, K::ArgumentList) };
        let m = self.start();
        self.arguments(close);
        self.finish_as(m, kind, Field::Arguments);
    }

    fn arguments(&mut self, close: Kind) {
        let saved = (std::mem::take(&mut self.no_lambda), std::mem::take(&mut self.in_query));
        self.bump();
        while self.cur() != close && !matches!(self.cur(), K::Eof | K::Semi | K::RBrace) {
            let before = self.pos;
            self.argument();
            if !self.eat(K::Comma) || self.pos == before {
                break;
            }
        }
        self.expect(close, "closing bracket expected");
        (self.no_lambda, self.in_query) = saved;
    }

    fn argument(&mut self) {
        let a = self.start();
        if self.at(K::Identifier) && self.nth(1) == K::Colon {
            self.name();
            self.bump();
        }
        if matches!(self.cur(), K::KwRef | K::KwOut | K::KwIn) {
            self.bump_as(K::Modifier, Field::None);
        }
        self.expression(Field::Expression);
        self.finish(a, K::Argument);
    }

    fn postfix(&mut self) -> Done {
        let done = self.primary();
        self.postfix_tail(done, false)
    }

    fn postfix_tail(&mut self, mut done: Done, in_conditional: bool) -> Done {
        loop {
            match self.cur() {
                K::Dot | K::Arrow => {
                    let m = self.precede(done, Field::Expression);
                    self.bump_as(self.cur(), Field::Operator);
                    self.simple_name(Field::Name, false);
                    done = self.finish(m, K::MemberAccessExpression);
                }
                K::LParen => {
                    let m = self.precede(done, Field::Expression);
                    self.argument_list();
                    done = self.finish(m, K::InvocationExpression);
                }
                K::LBracket => {
                    let m = self.precede(done, Field::Expression);
                    self.argument_list();
                    done = self.finish(m, K::ElementAccessExpression);
                }
                K::PlusPlus | K::MinusMinus => {
                    let m = self.precede(done, Field::Expression);
                    self.bump_as(self.cur(), Field::Operator);
                    done = self.finish(m, K::PostfixUnaryExpression);
                }
                K::Bang => {
                    // `a?.b!` suppresses the whole conditional access unless the chain goes on.
                    if in_conditional {
                        let mut i = self.pos;
                        while self.kind_at(i) == K::Bang {
                            i += 1;
                        }
                        let continues = matches!(self.kind_at(i), K::Dot | K::LParen | K::LBracket)
                            || self.kind_at(i) == K::Question && matches!(self.kind_at(i + 1), K::Dot | K::LBracket);
                        if !continues {
                            return done;
                        }
                    }
                    let m = self.precede(done, Field::Expression);
                    self.bump_as(K::Bang, Field::Operator);
                    done = self.finish(m, K::PostfixUnaryExpression);
                }
                K::Question if self.nth(1) == K::Dot || self.nth(1) == K::LBracket && self.adjacent(self.pos) => {
                    let m = self.precede(done, Field::Expression);
                    self.bump_as(K::Question, Field::Operator);
                    let b = self.start();
                    let binding = if self.eat(K::Dot) {
                        self.simple_name(Field::Name, false);
                        self.finish(b, K::MemberBindingExpression)
                    } else {
                        self.argument_list();
                        self.finish(b, K::ElementBindingExpression)
                    };
                    let mut rest = self.postfix_tail(binding, true);
                    let (kind, count) = if self.at(K::Gt) { self.right_angles() } else { (self.cur(), 1) };
                    if is_assignment(kind) {
                        let a = self.precede(rest, Field::Left);
                        self.bump_joined(kind, count, Field::Operator);
                        self.expression(Field::Right);
                        rest = self.finish(a, K::AssignmentExpression);
                    }
                    self.set_field(rest, Field::Value);
                    done = self.finish(m, K::ConditionalAccessExpression);
                }
                _ => return done,
            }
        }
    }

    fn initializer(&mut self, field: Field) {
        let saved = (std::mem::take(&mut self.no_lambda), std::mem::take(&mut self.in_query));
        let m = self.start();
        self.expect(K::LBrace, "'{' expected");
        while !matches!(self.cur(), K::RBrace | K::Eof) {
            let before = self.pos;
            if self.at(K::LBracket) && self.after_match(self.pos).is_some_and(|e| self.kind_at(e) == K::Eq) {
                let b = self.start();
                self.argument_list();
                let target = self.finish(b, K::ElementBindingExpression);
                let a = self.precede(target, Field::Left);
                self.bump_as(K::Eq, Field::Operator);
                self.variable_initializer(Field::Right);
                self.finish(a, K::AssignmentExpression);
            } else {
                self.variable_initializer(Field::None);
            }
            if !self.eat(K::Comma) || self.pos == before {
                break;
            }
        }
        self.expect(K::RBrace, "'}' expected");
        self.finish_as(m, K::InitializerExpression, field);
        (self.no_lambda, self.in_query) = saved;
    }

    fn primary(&mut self) -> Done {
        match self.cur() {
            k if k.is_literal() => self.bump(),
            K::Identifier => {
                // Declaration expressions: `out var x`, `(int a, var b) = ...`, `var (a, b) = ...`.
                if self.at_var_deconstruction() {
                    let m = self.start();
                    self.bump_as(K::ImplicitType, Field::Type);
                    self.designation();
                    return self.finish(m, K::DeclarationExpression);
                }
                if self.declaration_expression_at(self.pos) {
                    return self.declaration_expression();
                }
                if self.nth(1) == K::ColonColon {
                    let m = self.start();
                    self.bump_as(K::Identifier, Field::Alias);
                    self.bump();
                    self.simple_name(Field::Name, false);
                    return self.finish(m, K::AliasQualifiedName);
                }
                self.simple_name(Field::None, false)
            }
            k if is_predefined(k) => {
                if self.declaration_expression_at(self.pos) {
                    return self.declaration_expression();
                }
                self.bump_as(K::PredefinedType, Field::None)
            }
            K::This | K::Base => self.bump(),
            K::InterpolatedStart => self.interpolated_string(),
            K::LParen => self.paren_or_tuple(),
            K::LBracket => self.collection_expression(),
            K::KwNew => self.creation(),
            K::KwStackalloc => {
                let m = self.start();
                self.bump();
                if self.at(K::LBracket) {
                    self.rank_specifier();
                } else {
                    self.sized_array_type();
                }
                if self.at(K::LBrace) {
                    self.initializer(Field::Initializer);
                }
                self.finish(m, K::StackallocExpression)
            }
            K::KwTypeof | K::KwSizeof => {
                let kind = if self.at(K::KwTypeof) { K::TypeofExpression } else { K::SizeofExpression };
                let m = self.start();
                self.bump();
                self.expect(K::LParen, "'(' expected");
                self.type_(Field::Type);
                self.expect(K::RParen, "')' expected");
                self.finish(m, kind)
            }
            K::KwDefault => {
                let m = self.start();
                self.bump();
                if self.eat(K::LParen) {
                    self.type_(Field::Type);
                    self.expect(K::RParen, "')' expected");
                }
                self.finish(m, K::DefaultExpression)
            }
            K::KwChecked | K::KwUnchecked => {
                let m = self.start();
                self.bump();
                self.paren_expression_in(Field::Expression);
                self.finish(m, K::CheckedExpression)
            }
            K::KwDelegate | K::KwStatic => match self.lambda_or_query() {
                Some(done) => done,
                None => self.missing_expression(),
            },
            K::KwThrow => self.expression(Field::None),
            _ => self.missing_expression(),
        }
    }

    fn missing_expression(&mut self) -> Done {
        self.error("expression expected");
        let m = self.start();
        self.finish(m, K::Error)
    }

    /// `T name` directly followed by a separator can only be a declaration expression.
    fn declaration_expression_at(&self, i: usize) -> bool {
        let Some(end) = self.scan_type(i) else { return false };
        self.kind_at(end) == K::Identifier && matches!(self.kind_at(end + 1), K::Comma | K::RParen) && !self.query_word(end) && self.kind_at(end - 1) != K::Star
            || self.kind_at(end) == K::Identifier
                && matches!(self.kind_at(end + 1), K::Comma | K::RParen)
                && matches!(self.kind_at(i.wrapping_sub(1)), K::KwOut)
    }

    fn declaration_expression(&mut self) -> Done {
        let m = self.start();
        self.type_(Field::Type);
        self.designation();
        self.finish(m, K::DeclarationExpression)
    }

    fn interpolated_string(&mut self) -> Done {
        let m = self.start();
        self.bump();
        loop {
            match self.cur() {
                K::StringContent => {
                    self.bump();
                }
                K::InterpolationOpen => {
                    let saved = (std::mem::take(&mut self.no_lambda), std::mem::take(&mut self.in_query));
                    let i = self.start();
                    self.bump();
                    self.expression(Field::Expression);
                    if self.at(K::Comma) {
                        let a = self.start();
                        self.bump();
                        self.expression(Field::Expression);
                        self.finish(a, K::InterpolationAlignment);
                    }
                    self.eat(K::InterpolationFormat);
                    while !matches!(self.cur(), K::InterpolationClose | K::InterpolatedEnd | K::Eof) {
                        self.skip_token("unexpected token in interpolation");
                    }
                    self.eat(K::InterpolationClose);
                    self.finish(i, K::Interpolation);
                    (self.no_lambda, self.in_query) = saved;
                }
                K::InterpolatedEnd => {
                    self.bump();
                    break;
                }
                _ => {
                    self.error("unterminated interpolated string");
                    break;
                }
            }
        }
        self.finish(m, K::InterpolatedStringExpression)
    }

    fn paren_or_tuple(&mut self) -> Done {
        if self.declaration_expression_at(self.pos) && !self.pattern_word(self.scan_type(self.pos).unwrap_or(0)) {
            return self.declaration_expression();
        }
        let saved = (std::mem::take(&mut self.no_lambda), std::mem::take(&mut self.in_query));
        let m = self.start();
        let done = if self.tuple_at(self.pos) {
            self.bump();
            while !matches!(self.cur(), K::RParen | K::Eof) {
                let before = self.pos;
                self.argument();
                if !self.eat(K::Comma) || self.pos == before {
                    break;
                }
            }
            self.expect(K::RParen, "')' expected");
            self.finish(m, K::TupleExpression)
        } else {
            self.bump();
            self.expression(Field::Expression);
            self.expect(K::RParen, "')' expected");
            self.finish(m, K::ParenthesizedExpression)
        };
        (self.no_lambda, self.in_query) = saved;
        done
    }

    fn collection_expression(&mut self) -> Done {
        let saved = (std::mem::take(&mut self.no_lambda), std::mem::take(&mut self.in_query));
        let m = self.start();
        self.bump();
        while !matches!(self.cur(), K::RBracket | K::Eof) {
            let before = self.pos;
            if self.at(K::DotDot) {
                let s = self.start();
                self.bump_as(K::DotDot, Field::Operator);
                self.expression(Field::Expression);
                self.finish(s, K::SpreadElement);
            } else if self.at_word("with") && self.nth(1) == K::LParen {
                let w = self.start();
                self.eat_word("with");
                self.argument_list();
                self.finish(w, K::WithElement);
            } else {
                self.expression(Field::None);
            }
            if !self.eat(K::Comma) || self.pos == before {
                break;
            }
        }
        self.expect(K::RBracket, "']' expected");
        (self.no_lambda, self.in_query) = saved;
        self.finish(m, K::CollectionExpression)
    }

    /// `int[3][]` after `new` or `stackalloc`.
    fn sized_array_type(&mut self) {
        let mut done = self.type_core();
        if self.at(K::Question) && self.nth(1) == K::LBracket || self.at(K::Star) {
            let kind = if self.at(K::Question) { K::NullableType } else { K::PointerType };
            let m = self.precede(done, Field::Type);
            self.bump();
            done = self.finish(m, kind);
        }
        let m = self.precede(done, Field::Type);
        while self.at(K::LBracket) {
            self.rank_specifier();
        }
        self.finish_as(m, K::ArrayType, Field::Type);
    }

    fn creation(&mut self) -> Done {
        let m = self.start();
        self.bump();
        match self.cur() {
            K::LBrace => {
                self.bump();
                while !matches!(self.cur(), K::RBrace | K::Eof) {
                    let before = self.pos;
                    let a = self.start();
                    if self.at(K::Identifier) && self.nth(1) == K::Eq {
                        self.name();
                        self.bump();
                    }
                    self.expression(Field::Expression);
                    self.finish(a, K::AnonymousObjectMember);
                    if !self.eat(K::Comma) || self.pos == before {
                        break;
                    }
                }
                self.expect(K::RBrace, "'}' expected");
                return self.finish(m, K::AnonymousObjectCreationExpression);
            }
            K::LBracket => {
                self.rank_specifier();
                self.initializer(Field::Initializer);
                return self.finish(m, K::ImplicitArrayCreationExpression);
            }
            K::LParen if self.scan_type_core(self.pos).is_none_or(|e| self.kind_at(e + usize::from(self.kind_at(e) == K::Question)) != K::LBracket) => {
                self.argument_list();
                if self.at(K::LBrace) {
                    self.initializer(Field::Initializer);
                }
                return self.finish(m, K::ImplicitObjectCreationExpression);
            }
            _ => {}
        }
        // Decide between array and object creation before emitting the type.
        let core_end = self.scan_type_core(self.pos).unwrap_or(self.pos);
        let mut i = core_end;
        while matches!(self.kind_at(i), K::Question | K::Star) {
            i += 1;
        }
        if self.kind_at(i) == K::LBracket {
            self.sized_array_type();
            if self.at(K::LBrace) {
                self.initializer(Field::Initializer);
            }
            return self.finish(m, K::ArrayCreationExpression);
        }
        self.type_in(Field::Type, true);
        if self.at(K::LParen) {
            self.argument_list();
        }
        if self.at(K::LBrace) {
            self.initializer(Field::Initializer);
        }
        self.finish(m, K::ObjectCreationExpression)
    }
}
