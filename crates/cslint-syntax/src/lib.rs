//! Source files as compact preorder arenas.
//!
//! A node's descendants are exactly the ids in `id + 1 .. subtree_end`, so child and descendant walks
//! are linear scans and `parent` is O(1). Comments, directives and inactive `#if` branches never
//! reach the parser (see [`lexer`]). Tree shapes follow Roslyn's.
//!
//! Files are leaked: a lint process loads a project once and every later stage wants `Copy` nodes
//! without a lifetime parameter.

mod kind;
pub mod lexer;
mod node;
mod parser;

pub use kind::{Field, Kind};
pub use lexer::{Comment, Directive, DirectiveKind};
pub use node::Node;

use rustc_hash::FxHashSet;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct SyntaxError {
    pub offset: u32,
    pub message: &'static str,
}

#[derive(Clone, Copy, Debug)]
struct NodeData {
    kind: Kind,
    field: Field,
    start: u32,
    end: u32,
    parent: u32,
    subtree_end: u32,
}

pub struct SourceFile {
    pub path: PathBuf,
    pub text: String,
    nodes: Vec<NodeData>,
    line_starts: Vec<u32>,
    pub comments: Vec<Comment>,
    pub directives: Vec<Directive>,
    /// Byte ranges removed by false `#if` conditions.
    pub inactive: Vec<std::ops::Range<u32>>,
    pub errors: Vec<SyntaxError>,
    pub generated: bool,
}

impl SourceFile {
    /// Parses `text` with the given preprocessor symbols and leaks the result.
    pub fn parse(path: PathBuf, text: String, defines: &FxHashSet<String>) -> &'static SourceFile {
        let lexed = lexer::lex(&text, defines);
        let (nodes, errors) = parser::parse(&text, &lexed.tokens);
        let line_starts = std::iter::once(0).chain(text.bytes().enumerate().filter(|(_, b)| *b == b'\n').map(|(i, _)| i as u32 + 1)).collect();
        let generated = is_generated(&path, &text);
        Box::leak(Box::new(SourceFile {
            path,
            text,
            nodes,
            line_starts,
            comments: lexed.comments,
            directives: lexed.directives,
            inactive: lexed.inactive,
            errors,
            generated,
        }))
    }

    pub fn root(&'static self) -> Node {
        Node::new(self, 0)
    }

    pub fn node(&'static self, id: u32) -> Node {
        Node::new(self, id)
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// Zero-based line and byte column.
    pub fn line_col(&self, offset: u32) -> (u32, u32) {
        let line = self.line_starts.partition_point(|&s| s <= offset) - 1;
        (line as u32, offset - self.line_starts[line])
    }

    /// Zero-based line and UTF-16 column, the unit Roslyn and ReSharper report.
    pub fn line_col_utf16(&self, offset: u32) -> (u32, u32) {
        let (line, col) = self.line_col(offset);
        let start = (offset - col) as usize;
        let prefix = self.text.get(start..offset as usize).unwrap_or("");
        let prefix = if line == 0 { prefix.trim_start_matches('\u{feff}') } else { prefix };
        (line, prefix.encode_utf16().count() as u32)
    }

    pub fn line_count(&self) -> u32 {
        self.line_starts.len() as u32
    }

    /// Byte range of a zero-based line including its terminator.
    pub fn line_range(&self, line: u32) -> std::ops::Range<u32> {
        let start = self.line_starts[line as usize];
        let end = self.line_starts.get(line as usize + 1).copied().unwrap_or(self.text.len() as u32);
        start..end
    }

    pub fn slice(&self, range: std::ops::Range<u32>) -> &str {
        self.text.get(range.start as usize..range.end as usize).unwrap_or("")
    }

    /// Whitespace that starts the line containing `offset`.
    pub fn indent_at(&self, offset: u32) -> &str {
        let line = self.slice(self.line_range(self.line_col(offset).0));
        &line[..line.len() - line.trim_start_matches([' ', '\t']).len()]
    }

    pub fn newline(&self) -> &'static str {
        if self.text.contains("\r\n") { "\r\n" } else { "\n" }
    }

    /// Whether a comment or directive lies inside `range`.
    pub fn has_trivia(&self, range: std::ops::Range<u32>) -> bool {
        self.comments_in(range.clone()).next().is_some() || self.directives.iter().any(|d| d.start < range.end && d.end > range.start)
    }

    pub fn comments_in(&self, range: std::ops::Range<u32>) -> impl Iterator<Item = &Comment> {
        let first = self.comments.partition_point(|c| c.start < range.start);
        self.comments[first..].iter().take_while(move |c| c.end <= range.end)
    }
}

fn is_generated(path: &Path, text: &str) -> bool {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_ascii_lowercase();
    if [".designer.cs", ".generated.cs", ".g.cs", ".g.i.cs"].iter().any(|s| name.ends_with(s)) || name.starts_with("temporarygeneratedfile_") {
        return true;
    }
    // Entity Framework migrations: `20240131120000_Initial.cs`.
    if name.split_once('_').is_some_and(|(stamp, _)| stamp.len() == 14 && stamp.bytes().all(|b| b.is_ascii_digit())) {
        return true;
    }
    for line in text.trim_start_matches('\u{feff}').lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if !line.starts_with("//") && !line.starts_with("/*") && !line.starts_with('*') {
            return false;
        }
        if line.contains("<auto-generated") || line.contains("<autogenerated") {
            return true;
        }
    }
    false
}
