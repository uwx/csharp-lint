//! Rule checks.
pub mod codestyle_shapes;
pub mod strict;

use cslint_lint::Check;
use std::sync::LazyLock;

pub static CHECKS: LazyLock<Vec<&'static Check>> = LazyLock::new(|| [codestyle_shapes::CHECKS, strict::CHECKS].into_iter().flatten().collect());
