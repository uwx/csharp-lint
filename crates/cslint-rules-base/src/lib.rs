//! Rule checks.
pub mod compiler;
pub mod compiler_references;
pub mod compiler_signatures;
pub mod edits;
pub mod extensions;
pub mod layout;
pub mod linq;
pub mod naming;
pub mod netquality;
pub mod netsecurity;
pub mod nullable_types;
pub mod refactor;
pub mod routes;
pub mod statements;
pub mod unreal;

use cslint_lint::Check;
use std::sync::LazyLock;

pub static CHECKS: LazyLock<Vec<&'static Check>> = LazyLock::new(|| {
    [
        compiler::CHECKS,
        compiler_references::CHECKS,
        compiler_signatures::CHECKS,
        layout::CHECKS,
        linq::CHECKS,
        naming::CHECKS,
        netquality::CHECKS,
        netsecurity::CHECKS,
        nullable_types::CHECKS,
        refactor::CHECKS,
        routes::CHECKS,
        statements::CHECKS,
        unreal::CHECKS,
    ]
    .into_iter()
    .flatten()
    .collect()
});
