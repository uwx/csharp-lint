//! Checks, grouped by what they look at.
pub mod annotations;
mod api;
mod arrange;
mod aspnet;
mod blank_lines;
mod blazor;
mod broader;
mod casts;
mod cls;
mod codestyle;
mod codestyle_shapes;
mod compiler;
mod compiler_assigned;
mod compiler_checks;
mod compiler_declarations;
mod compiler_references;
mod compiler_signatures;
mod contracts;
mod dataflow;
mod declarations;
mod design;
pub mod edits;
mod expressions;
mod indent;
mod interop;
mod layout;
mod linq;
mod loops;
mod members;
mod misleading;
mod naming;
mod nesting;
mod netapi;
mod netdesign;
mod netdesign_types;
mod netmisc;
mod netquality;
mod netsecurity;
mod netusage;
mod netweb;
mod nullable;
mod nullable_types;
mod ownership;
mod patterns;
mod platforms;
mod promises;
mod refactor;
mod regex;
mod routes;
mod shapes;
mod smells;
mod solution;
mod spacing;
mod statements;
mod strict;
mod structure;
mod style;
mod suggestions;
mod tidy;
mod unity;
mod usage;

use super::Check;
use std::sync::LazyLock;

pub static CHECKS: LazyLock<Vec<&'static Check>> = LazyLock::new(|| {
    [
        annotations::CHECKS,
        api::CHECKS,
        arrange::CHECKS,
        blank_lines::CHECKS,
        casts::CHECKS,
        cls::CHECKS,
        codestyle::CHECKS,
        codestyle_shapes::CHECKS,
        compiler::CHECKS,
        compiler_checks::CHECKS,
        compiler_signatures::CHECKS,
        contracts::CHECKS,
        dataflow::CHECKS,
        loops::CHECKS,
        members::CHECKS,
        naming::CHECKS,
        nesting::CHECKS,
        netapi::CHECKS,
        netdesign::CHECKS,
        netdesign_types::CHECKS,
        netquality::CHECKS,
        netsecurity::CHECKS,
        netusage::CHECKS,
        netweb::CHECKS,
        ownership::CHECKS,
        broader::CHECKS,
        regex::CHECKS,
        aspnet::CHECKS,
        blazor::CHECKS,
        interop::CHECKS,
        compiler_assigned::CHECKS,
        compiler_declarations::CHECKS,
        compiler_references::CHECKS,
        promises::CHECKS,
        routes::CHECKS,
        indent::CHECKS,
        layout::CHECKS,
        spacing::CHECKS,
        suggestions::CHECKS,
        linq::CHECKS,
        netmisc::CHECKS,
        misleading::CHECKS,
        platforms::CHECKS,
        nullable::CHECKS,
        nullable_types::CHECKS,
        declarations::CHECKS,
        design::CHECKS,
        expressions::CHECKS,
        patterns::CHECKS,
        refactor::CHECKS,
        shapes::CHECKS,
        solution::CHECKS,
        statements::CHECKS,
        structure::CHECKS,
        strict::CHECKS,
        tidy::CHECKS,
        smells::CHECKS,
        style::CHECKS,
        unity::CHECKS,
        usage::CHECKS,
    ]
    .into_iter()
    .flatten()
    .collect()
});

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lint::REGISTRY;

    #[test]
    fn every_reported_id_is_in_the_catalog() {
        let unknown: Vec<_> = CHECKS.iter().flat_map(|c| c.ids).filter(|id| REGISTRY.get(id).is_none()).collect();
        assert!(unknown.is_empty(), "{unknown:?}");
    }
}
