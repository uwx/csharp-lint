//! Prints syntax trees: `cargo run --example tree -- file.cs`, or with `--spans`, one
//! `file<TAB>kind<TAB>start<TAB>end` line (UTF-16 offsets) per node for tools/treecmp.
use cslint_core::syntax::{Field, Node, SourceFile};

fn print(node: Node, depth: usize) {
    let field = if node.field() == Field::None { String::new() } else { format!("{:?}: ", node.field()) };
    let text = if node.is_leaf() { format!(" {:?}", node.text()) } else { String::new() };
    println!("{:w$}{field}{:?}{text}", "", node.kind(), w = depth * 2);
    node.children().for_each(|c| print(c, depth + 1));
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let spans = args.first().is_some_and(|a| a == "--spans");
    if spans {
        args = std::fs::read_to_string(&args[1]).unwrap_or_default().lines().map(str::to_string).collect();
    }
    let mut out = String::new();
    for path in args {
        let Ok(text) = std::fs::read_to_string(&path) else { continue };
        let file = SourceFile::parse(path.clone().into(), text, &Default::default());
        if !spans {
            println!("errors: {:?}", file.errors);
            print(file.root(), 0);
            continue;
        }
        let mut utf16 = vec![0u32; file.text.len() + 1];
        let mut at = 0;
        for (i, c) in file.text.char_indices() {
            utf16[i] = at;
            at += c.len_utf16() as u32;
            for slot in &mut utf16[i + 1..i + c.len_utf8()] {
                *slot = at;
            }
        }
        utf16[file.text.len()] = at;
        let bom = u32::from(file.text.starts_with('\u{feff}'));
        for node in file.root().walk().filter(|n| n.is_named()) {
            use std::fmt::Write;
            let _ = writeln!(
                out,
                "{path}\t{:?}\t{}\t{}",
                node.kind(),
                utf16[node.start() as usize].saturating_sub(bom),
                utf16[node.end() as usize].saturating_sub(bom)
            );
        }
    }
    print!("{out}");
}
