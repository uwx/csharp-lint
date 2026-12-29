# csharp-lint

A **C# linter and autofixer** written in Rust that reports the rules of the
**C# compiler** (`CS*`), the **.NET SDK analyzers** (`CA*`, `IDE*`) and
**ReSharper** under their original ids, and is configured like
[oxlint](https://oxc.rs/docs/guide/usage/linter).

It parses, binds and analyzes projects itself: no .NET runtime, build or
ReSharper installation takes part in a run. Projects must be restored, because
types come from the referenced assemblies. Existing ReSharper `.DotSettings` and
`.editorconfig` settings (severities, style options and naming rules) are read
and layered with `.csharplintrc.json`. Optional Roslyn analyzer execution
(`--analyzers` or `"analyzers": {"enabled": true}`) hosts the installed CoreCLR
through `hostfxr` and runs project and custom analyzers, including their code
fixes under `--fix-suggestions`.

## Status

**Early.** 1676 of 1708 known rules are implemented. `csharp-lint rules` lists
all of them and marks the implemented ones; configuring a rule that is not
implemented prints a warning.

The implemented rules are compared with the original tools on real projects:

| Compared with `inspectcode` 2026.2 | Projects | Same | Extra | Missed |
| --- | ---: | ---: | ---: | ---: |
| Projects the rules were developed on | 12 | 4021 | 173 | 163 |
| Projects used less for tuning | 3 | 1076 | 46 | 102 |

Expect more differences on code unlike these.

Fixes are applied to the sources in `fixtures/compile` and the results compiled
(`cargo test -- --ignored`, needs the .NET 10 SDK). That does not cover every fix,
and compiling does not prove unchanged behavior: review fixes before committing.

## Install

```sh
cargo build --release    # target/release/csharp-lint
```

Or install the native binary as a .NET tool (needs .NET 10 SDK or newer; Windows
x64, Linux x64 and macOS arm64):

```sh
dotnet tool install -g csharp-lint
```

Rust 1.90 or newer. The release workflow packs the .NET tool packages and
pushes them to NuGet for `v*` tags when `NUGET_USER` is configured.

## Quick start

```sh
csharp-lint                       # solution or projects in the current directory
csharp-lint src/App/App.csproj    # one project
csharp-lint --diff                # show safe fixes
csharp-lint --fix                 # apply them
csharp-lint --fix-suggestions     # also apply behavior-changing fixes
csharp-lint --analyzers           # also run Roslyn analyzers via CoreCLR
csharp-lint init                  # write a starter .csharplintrc.json
```

See [USAGE.md](USAGE.md) for configuration, suppression and output formats.
