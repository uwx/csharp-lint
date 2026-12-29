//! Rule checks.
pub mod annotations;
pub mod aspnet;
pub mod blank_lines;
pub mod blazor;
pub mod broader;
pub mod casts;
pub mod cqrs;
pub mod dataflow;
pub mod declarations;
pub mod expressions;
pub mod indent;
pub mod loops;
pub mod members;
pub mod misleading;
pub mod nesting;
pub mod odin;
pub mod ownership;
pub mod promises;
pub mod regex;
pub mod shapes;
pub mod smells;
pub mod spacing;
pub mod style;
pub mod suggestions;
pub mod tidy;
pub mod usage;

use cslint_lint::Check;
use std::sync::LazyLock;

pub static CHECKS: LazyLock<Vec<&'static Check>> = LazyLock::new(|| {
    [
        annotations::CHECKS,
        aspnet::CHECKS,
        blank_lines::CHECKS,
        blazor::CHECKS,
        broader::CHECKS,
        casts::CHECKS,
        cqrs::CHECKS,
        dataflow::CHECKS,
        declarations::CHECKS,
        expressions::CHECKS,
        indent::CHECKS,
        loops::CHECKS,
        members::CHECKS,
        misleading::CHECKS,
        nesting::CHECKS,
        odin::CHECKS,
        ownership::CHECKS,
        promises::CHECKS,
        regex::CHECKS,
        shapes::CHECKS,
        smells::CHECKS,
        spacing::CHECKS,
        style::CHECKS,
        suggestions::CHECKS,
        tidy::CHECKS,
        usage::CHECKS,
    ]
    .into_iter()
    .flatten()
    .collect()
});
