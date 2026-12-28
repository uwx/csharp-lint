//! Rule checks.
pub mod compiler_assigned;
pub mod compiler_checks;
pub mod compiler_declarations;
pub mod nullable;

use cslint_lint::Check;
use std::sync::LazyLock;

pub static CHECKS: LazyLock<Vec<&'static Check>> =
    LazyLock::new(|| [compiler_assigned::CHECKS, compiler_checks::CHECKS, compiler_declarations::CHECKS, nullable::CHECKS].into_iter().flatten().collect());
