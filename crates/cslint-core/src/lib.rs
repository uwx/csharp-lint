//! C# lint engine facade: public lint API and all rule crates.
pub mod rules;
pub use cslint_lint::{dotsettings, project, semantic, syntax, workspace};

/// Registers which catalog rules have checks.
pub fn init() {
    cslint_lint::set_implemented(rules::CHECKS.iter().flat_map(|c| c.ids.iter().copied()));
}

pub mod lint {
    pub use cslint_lint::*;

    /// Lints the workspace with every rule crate.
    pub fn run(workspace: &cslint_lint::workspace::Workspace, config: &cslint_lint::config::Config) -> Vec<cslint_lint::Diagnostic> {
        cslint_lint::run_with(workspace, config, &crate::rules::CHECKS)
    }
}
