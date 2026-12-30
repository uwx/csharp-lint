//! Prints a project's evaluated references, dependency sources, global usings and defines for tools/typecmp.
use cslint_core::workspace::Workspace;
fn main() {
    let path = std::env::args().nth(1).unwrap_or_default();
    let arena = cslint_core::lint::Bump::new();
    let Ok(workspace) = Workspace::load(&arena, &[path.into()], None) else { return };
    for project in workspace.selected() {
        project.info.references.iter().for_each(|r| println!("{}", r.display()));
        project.info.global_usings.iter().for_each(|u| println!("using {u}"));
        project.info.defines.iter().for_each(|d| println!("define {d}"));
        for dependency in &project.projects {
            println!("project {}", dependency.info.assembly_name);
            dependency.info.global_usings.iter().for_each(|u| println!("pusing {u}"));
            dependency.info.references.iter().for_each(|r| println!("{}", r.display()));
            dependency.files.iter().for_each(|f| println!("source {}", f.path.display()));
        }
    }
}
