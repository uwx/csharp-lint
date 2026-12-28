# AGENTS.md

## Invariants

1. **Silent when unsure.** Anything that does not resolve gets an error type that
   converts to everything. Rules must not report or fix on top of it.
2. **Fixes keep behavior** unless marked `Safety::Suggestion`. Overlapping fixes
   never apply together; a fix that relies on a node must include it in its edit.
3. **Own wording.** Catalogs hold ids, severities and categories only. Messages
   are written for this project.
4. **Safe Rust.** `unsafe_code` is denied workspace-wide.

## Map

- `crates/cslint-core/src/syntax/`: lexer, parser, tree
- `crates/cslint-core/src/semantic/`: assembly metadata, declarations, binding
- `crates/cslint-core/src/project.rs`, `workspace.rs`: project evaluation, references
- `crates/cslint-core/src/lint/`: engine, configuration, suppression, flow, fixes
- `crates/cslint-core/src/lint/rules/`: rules by theme, registered in `mod.rs`
- `crates/cslint-cli/`: the `csharp-lint` command
- `crates/cslint-verify/`: comparison with ReSharper reports
- `catalog/`: known rules; `tools/catalog` generates it
- `fixtures/rules/*.cs`: `// rules:` header and `//~ RuleId` markers;
  `fixtures/fixed/` holds the expected text after fixing

## Checks

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
UPDATE_FIXTURES=1 cargo test -p cslint-core --test fixtures    # rewrite fixtures/fixed
target/release/csharp-lint schema > configuration_schema.json  # after adding rules or options
```

New rules also need a comparison with the original tool on real projects. After
changing fixes, enable every rule, fix a copy, rebuild it and run its tests:
unsafe combinations have only ever shown up there.
