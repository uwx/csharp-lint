//! JSON schema of `.csharplintrc.json`, for completion and validation in editors.

use super::{REGISTRY, options};
use serde_json::{Map, Value, json};
use std::collections::BTreeSet;

pub fn schema() -> Value {
    let mut rules = Map::new();
    for r in REGISTRY.rules.iter().filter(|r| r.implemented()) {
        let mut own = Map::new();
        for o in options::of(&r.id) {
            own.insert(o.key.into(), if o.values.is_empty() { json!({ "type": "string" }) } else { json!({ "enum": o.values }) });
        }
        let value = if own.is_empty() {
            json!({ "$ref": "#/definitions/severity" })
        } else {
            json!({ "oneOf": [
                { "$ref": "#/definitions/severity" },
                { "type": "array", "minItems": 1, "maxItems": 2,
                  "items": [{ "$ref": "#/definitions/severity" }, { "type": "object", "additionalProperties": false, "properties": own }] }
            ] })
        };
        rules.insert(r.id.clone(), value);
    }
    let categories: BTreeSet<&str> = REGISTRY.rules.iter().map(|r| r.category.as_str()).filter(|c| !c.is_empty()).collect();
    let plugins: BTreeSet<&str> = REGISTRY.rules.iter().map(|r| r.source.as_str()).collect();
    let severities: Map<String, Value> = categories.iter().map(|c| (c.to_string(), json!({ "$ref": "#/definitions/severity" }))).collect();
    let strings = json!({ "type": "array", "items": { "type": "string" } });
    json!({
        "$schema": "http://json-schema.org/draft-07/schema#",
        "title": "csharp-lint configuration",
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "$schema": { "type": "string" },
            "extends": { "type": "array", "items": { "type": "string" }, "description": "Configurations to start from, relative to this file." },
            "plugins": { "type": "array", "items": { "enum": plugins }, "description": "Rule sources to enable; all when absent." },
            "categories": { "type": "object", "additionalProperties": false, "properties": severities },
            "rules": { "$ref": "#/definitions/rules" },
            "overrides": { "type": "array", "items": {
                "type": "object", "additionalProperties": false, "required": ["files"],
                "properties": { "files": strings, "excludeFiles": strings, "rules": { "$ref": "#/definitions/rules" } }
            } },
            "ignorePatterns": strings,
            "analyzers": {
                "type": "object",
                "additionalProperties": false,
                "description": "Run Roslyn analyzers through the installed CoreCLR via hostfxr.",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "paths": strings,
                    "project": { "type": "boolean" }
                }
            }
        },
        "definitions": {
            "severity": { "enum": ["off", "allow", "hint", "suggestion", "warn", "warning", "error", "deny", 0, 1, 2] },
            "rules": { "type": "object", "properties": rules }
        }
    })
}
