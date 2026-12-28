//! All checks, grouped into rule crates.
use cslint_lint::Check;
use std::sync::LazyLock;

pub static CHECKS: LazyLock<Vec<&'static Check>> = LazyLock::new(|| {
    [
        cslint_rules_base::CHECKS.as_slice(),
        cslint_rules_style::CHECKS.as_slice(),
        cslint_rules_strict::CHECKS.as_slice(),
        cslint_rules_compiler::CHECKS.as_slice(),
        cslint_rules_net::CHECKS.as_slice(),
        cslint_rules_general::CHECKS.as_slice(),
    ]
    .into_iter()
    .flatten()
    .copied()
    .collect()
});

#[cfg(test)]
mod tests {
    use super::*;
    use cslint_lint::REGISTRY;

    #[test]
    fn committed_schema_is_current() {
        crate::init();
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../configuration_schema.json");
        let committed: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        assert!(committed == cslint_lint::schema::schema(), "run `csharp-lint schema > configuration_schema.json`");
    }

    #[test]
    fn every_reported_id_is_in_the_catalog() {
        let unknown: Vec<_> = CHECKS.iter().flat_map(|c| c.ids).filter(|id| REGISTRY.get(id).is_none()).collect();
        assert!(unknown.is_empty(), "{unknown:?}");
    }
}
