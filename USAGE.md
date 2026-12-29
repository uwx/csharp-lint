# Usage

```
csharp-lint [OPTIONS] [PATH]...
```

`PATH` is a solution, project, directory or `.cs` file; the default is the
current directory. A `.cs` file is analyzed as part of its project.

| Option | Meaning |
| --- | --- |
| `-c, --config FILE` | Configuration file; otherwise the closest one at or above the current directory |
| `--fix` | Apply safe fixes |
| `--fix-suggestions` | Also apply fixes that may change behavior |
| `--diff` | Print fixes as a diff, write nothing |
| `-A`, `-W`, `-D RULE` | Turn a rule off, report it as a warning, report it as an error |
| `-e, --severity LEVEL` | Lowest severity to report: `hint`, `suggestion` (default), `warning`, `error` |
| `--max-warnings N` | Fail when there are more warnings |
| `-f, --format FORMAT` | `default`, `unix`, `github`, `json`, `sarif`, `xml` (ReSharper's format) |
| `-o, --output FILE` | Write the report to a file |
| `--target-framework TFM` | Framework to analyze in multi-targeted projects |
| `--analyzers` | Run Roslyn analyzers through the installed CoreCLR |
| `--analyzer PATH` | Extra Roslyn analyzer assembly to run (implies `--analyzers`) |

Exit codes: `0` clean, `1` errors, too many warnings, or fixes shown by
`--diff`, `2` the run failed.

Other commands: `rules [--implemented] [--json]`, `schema`, `init`.

## Configuration

`.csharplintrc.json` is JSON with comments and trailing commas:

```jsonc
{
  "$schema": "./configuration_schema.json",
  "extends": ["../shared.json"],
  "plugins": ["compiler", "codestyle", "netanalyzers", "resharper"],
  "categories": { "Performance": "warn" },
  "rules": {
    "RedundantUsingDirective": "error",
    "CA1805": "off",
    "IDE0011": ["warn", { "csharp_prefer_braces": "when_multiline" }]
  },
  "overrides": [
    { "files": ["**/*.Tests/**"], "excludeFiles": ["**/Shared/**"], "rules": { "CS4014": "off" } }
  ],
  "ignorePatterns": ["**/Generated/**"],
  "analyzers": {
    "enabled": false,
    "paths": ["path/to/CustomAnalyzer.dll"],
    "project": true
  }
}
```

`analyzers` is optional and off by default. When enabled, `csharp-lint` loads the
installed .NET CoreCLR through `hostfxr` and runs Roslyn analyzers in a managed
bridge: `<Analyzer>` items, NuGet analyzer assets and the SDK's .NET analyzers
(when `project` is true), plus any `paths`. Analyzer diagnostics are merged with
the native checks and deduplicated by file, rule and line. Custom analyzer ids
are reported with source `analyzer`. With `--fix-suggestions` (and `--diff
--fix-suggestions`) analyzer code fixes are applied too, but only when they edit
the diagnosed document; fixes that add files or change other documents are
skipped. Analyzer fixes are treated as suggestions because Roslyn does not mark
their safety. This needs a .NET SDK with Roslyn at build time and runtime;
without one the optional support is unavailable.

Severities are `off`, `hint`, `suggestion`, `warn` and `error`; `0`, `1` and `2`
mean `off`, `warn` and `error`. Rule options are the SDK's `.editorconfig` style
options and are checked when the file is loaded. `configuration_schema.json` has
every rule and option.

Existing settings keep working. Lowest precedence first:

1. rule defaults and the project's `NoWarn`
2. ReSharper `.DotSettings`
3. `.editorconfig`: `dotnet_diagnostic.ID.severity`,
   `dotnet_analyzer_diagnostic[.category-NAME].severity`,
   `resharper_NAME_highlighting` and the `csharp_*`/`dotnet_*` style options
4. `.csharplintrc.json`: `categories`, `rules`, then matching `overrides`
5. `-A`, `-W`, `-D`

## Suppressing findings

```csharp
#pragma warning disable CA1822
#pragma warning restore CA1822

[SuppressMessage("Performance", "CA1822:Mark members as static")]

// ReSharper disable once UnusedMember.Global
// csharp-lint-disable-next-line CA1822 -- the reason
// csharp-lint-disable-line CA1822
// csharp-lint-disable CA1822
// csharp-lint-enable CA1822
```

`[assembly: SuppressMessage(...)]` with `Target` covers that declaration, as in
`GlobalSuppressions.cs`. Compiler warnings ignore the attribute.
