//! Prints the bound type of every expression of a project for tools/typecmp:
//! `file<TAB>kind<TAB>start<TAB>end<TAB>type<TAB>symbol`, offsets in UTF-16 units.
use cslint_core::semantic::bind;
use cslint_core::workspace::Workspace;
use std::fmt::Write;

fn main() {
    let path = std::env::args().nth(1).unwrap_or_default();
    let start = std::time::Instant::now();
    let arena = cslint_core::lint::Bump::new();
    let workspace = match Workspace::load(&arena, &[path.into()], None) {
        Ok(w) => w,
        Err(e) => return eprintln!("{e:#}"),
    };
    let Some(project) = workspace.selected().next() else { return };
    eprintln!("{} projects, {} sources, loaded {:?}", workspace.projects.len(), project.files.len(), start.elapsed());
    let models: Vec<_> = project.files.iter().map(|f| bind::bind(project, f)).collect();
    eprintln!("bound {:?}", start.elapsed());
    let mut out = String::new();
    for model in &models {
        let text = &model.file.text;
        let bom = usize::from(text.starts_with('\u{feff}'));
        let mut utf16 = vec![0usize; text.len() + 1];
        let mut at = 0;
        for (i, c) in text.char_indices() {
            utf16[i] = at;
            at += c.len_utf16();
        }
        utf16[text.len()] = at;
        for (node, info) in model.nodes().filter(|(n, _)| n.kind().is_expression()) {
            let symbol = info.sym.member().map_or(String::new(), |m| format!("{}/{}", m.name, m.params.len()));
            let _ = writeln!(
                out,
                "{}\t{:?}\t{}\t{}\t{}\t{symbol}",
                model.file.path.display(),
                node.kind(),
                utf16[node.start() as usize].saturating_sub(bom),
                utf16[node.end() as usize].saturating_sub(bom),
                info.ty.bare(project.world).display()
            );
        }
    }
    print!("{out}");
}
