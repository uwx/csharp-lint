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
    pub fn run<'a>(workspace: &cslint_lint::workspace::Workspace<'a>, config: &cslint_lint::config::Config) -> Vec<cslint_lint::Diagnostic<'a>> {
        cslint_lint::run_with(workspace, config, &crate::rules::CHECKS)
    }

    pub fn run_filtered<'a>(
        workspace: &cslint_lint::workspace::Workspace<'a>,
        config: &cslint_lint::config::Config,
        only: &std::collections::HashSet<std::path::PathBuf>,
    ) -> Vec<cslint_lint::Diagnostic<'a>> {
        cslint_lint::run_with_filtered(workspace, config, &crate::rules::CHECKS, Some(only))
    }

    pub fn run_session<'a>(session: &cslint_lint::Session<'a>, config: &cslint_lint::config::Config) -> Vec<cslint_lint::Diagnostic<'a>> {
        session.run(config, &crate::rules::CHECKS)
    }

    pub fn run_session_filtered<'a>(
        session: &cslint_lint::Session<'a>,
        config: &cslint_lint::config::Config,
        only: &std::collections::HashSet<std::path::PathBuf>,
    ) -> Vec<cslint_lint::Diagnostic<'a>> {
        session.run_filtered(config, &crate::rules::CHECKS, only)
    }
}
