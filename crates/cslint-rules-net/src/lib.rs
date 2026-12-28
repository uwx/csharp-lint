//! Rule checks.
pub mod api;
pub mod cls;
pub mod contracts;
pub mod design;
pub mod interop;
pub mod netapi;
pub mod netdesign;
pub mod netdesign_types;
pub mod netmisc;
pub mod netusage;
pub mod netweb;
pub mod platforms;

use cslint_lint::Check;
use std::sync::LazyLock;

pub static CHECKS: LazyLock<Vec<&'static Check>> = LazyLock::new(|| {
    [
        api::CHECKS,
        cls::CHECKS,
        contracts::CHECKS,
        design::CHECKS,
        interop::CHECKS,
        netapi::CHECKS,
        netdesign::CHECKS,
        netdesign_types::CHECKS,
        netmisc::CHECKS,
        netusage::CHECKS,
        netweb::CHECKS,
        platforms::CHECKS,
    ]
    .into_iter()
    .flatten()
    .collect()
});
