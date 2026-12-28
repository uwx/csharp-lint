//! Rule checks.
pub mod arrange;
pub mod codestyle;
pub mod patterns;
pub mod solution;
pub mod structure;
pub mod unity;

use cslint_lint::Check;
use std::sync::LazyLock;

pub static CHECKS: LazyLock<Vec<&'static Check>> = LazyLock::new(|| {
    [arrange::CHECKS, codestyle::CHECKS, patterns::CHECKS, solution::CHECKS, structure::CHECKS, unity::CHECKS].into_iter().flatten().collect()
});
