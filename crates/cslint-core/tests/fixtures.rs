//! Lints every file in `fixtures/rules` and compares the findings with the `//~ Rule` markers in it.
//!
//! `// rules: A B` on the first line selects the rules to run; `fixtures/rules/.editorconfig` sets style options. A marker lists the rules expected on
//! its line. When `fixtures/fixed/<name>.cs` exists, applying all fixes must produce that file, and
//! fixing the result again must change nothing. Set `UPDATE_FIXTURES=1` to rewrite the fixed files.

use cslint_core::lint::config::Config;
use cslint_core::lint::{Diagnostic, REGISTRY, Safety, Severity, fix, run};
use cslint_core::workspace::Workspace;
use rayon::prelude::*;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

fn selected(text: &str) -> Vec<usize> {
    let line = text.lines().next().unwrap_or("");
    let names = line.strip_prefix("// rules:").expect("a fixture starts with `// rules:`");
    names.split_whitespace().map(|n| REGISTRY.index(n).unwrap_or_else(|| panic!("unknown rule {n}"))).collect()
}

fn lint<'a>(arena: &'a cslint_core::lint::Bump<'a>, path: &Path, rules: &[usize]) -> Vec<Diagnostic<'a>> {
    let mut config = Config::default();
    config.command_line = (0..REGISTRY.rules.len()).map(|i| (i, Severity::Off)).collect();
    config.command_line.extend(rules.iter().map(|i| (*i, Severity::Warning)));
    // Web code needs the references of a project next to it.
    let project = path.with_extension("csproj");
    let input = if project.exists() { project } else { path.to_path_buf() };
    let workspace = Workspace::load(arena, &[input], None).expect("fixture loads");
    run(&workspace, &config)
}

fn without_markers(text: &str) -> String {
    text.lines().map(|l| l.split("//~").next().unwrap_or(l).trim_end().to_string() + "\n").collect()
}

/// A place outside the repository, so that no project file is picked up.
fn copy_of(path: &Path) -> PathBuf {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    let dir = DIR.get_or_init(|| {
        let dir = std::env::temp_dir().join(format!("cslint-fixture-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        std::fs::copy(root().join("rules/.editorconfig"), dir.join(".editorconfig")).expect("options");
        if let Ok(entries) = std::fs::read_dir(root().join("rules/ProjectSettings")) {
            let settings = dir.join("ProjectSettings");
            std::fs::create_dir_all(&settings).expect("settings dir");
            for entry in entries.flatten() {
                if entry.path().is_file() {
                    std::fs::copy(entry.path(), settings.join(entry.file_name())).expect("settings file");
                }
            }
        }
        dir
    });
    let name = path.file_name().expect("file name");
    let stem = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let project = root().join("projects").join(format!("{stem}.csproj"));
    if project.exists() {
        let own = dir.join(&stem);
        std::fs::create_dir_all(&own).expect("temp dir");
        std::fs::copy(&project, own.join(format!("{stem}.csproj"))).expect("fixture project");
        let aux = root().join("support").join(&stem);
        if aux.is_dir() {
            copy_tree(&aux, &own);
        }
        return own.join(name);
    }
    if !stem.starts_with("aspnet") {
        return dir.join(name);
    }
    let own = dir.join(&stem);
    std::fs::create_dir_all(&own).expect("temp dir");
    std::fs::write(own.join(name).with_extension("csproj"), WEB_PROJECT).expect("project");
    own.join(name)
}

fn copy_tree(from: &Path, to: &Path) {
    let Ok(entries) = std::fs::read_dir(from) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let dest = to.join(entry.file_name());
        if path.is_dir() {
            std::fs::create_dir_all(&dest).expect("aux dir");
            copy_tree(&path, &dest);
        } else {
            std::fs::copy(&path, &dest).expect("aux file");
        }
    }
}

const WEB_PROJECT: &str = r#"<Project Sdk="Microsoft.NET.Sdk.Web">
  <PropertyGroup><TargetFramework>net10.0</TargetFramework><ImplicitUsings>enable</ImplicitUsings></PropertyGroup>
</Project>
"#;

fn fixed(path: &Path, rules: &[usize], source: &str) -> String {
    let copy = copy_of(path);
    let mut text = without_markers(source);
    for _ in 0..50 {
        std::fs::write(&copy, &text).expect("write copy");
        let arena = cslint_core::lint::Bump::new();
        let found = lint(&arena, &copy, rules);
        let (next, count) = fix::apply(&text, &found.iter().collect::<Vec<_>>(), Safety::Suggestion);
        if count == 0 {
            return text;
        }
        text = next;
    }
    panic!("{}: fixes do not converge", path.display());
}

#[test]
fn fixtures_report_exactly_their_markers() {
    let entries: Vec<PathBuf> =
        std::fs::read_dir(root().join("rules")).expect("fixtures").flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "cs")).collect();
    let results: Vec<(String, Vec<String>)> = entries
        .par_iter()
        .map(|path| {
            let text = std::fs::read_to_string(path).expect("readable fixture").replace("\r\n", "\n");
            let rules = selected(&text);
            let mut expected = BTreeSet::new();
            let mut covered = Vec::new();
            for (i, line) in text.lines().enumerate() {
                for id in line.split_once("//~").map_or("", |(_, m)| m).split_whitespace() {
                    expected.insert((i as u32 + 1, id.to_string()));
                    covered.push(id.to_string());
                }
            }
            let copy = copy_of(path);
            std::fs::write(&copy, without_markers(&text)).expect("write copy");
            let arena = cslint_core::lint::Bump::new();
            let actual: BTreeSet<(u32, String)> =
                lint(&arena, &copy, &rules).iter().map(|d| (d.file.line_col(d.range.start).0 + 1, d.rule.id.clone())).collect();
            let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
            let mut failures = Vec::new();
            for (line, id) in expected.difference(&actual) {
                failures.push(format!("{name}:{line}: missing {id}"));
            }
            for (line, id) in actual.difference(&expected) {
                failures.push(format!("{name}:{line}: unexpected {id}"));
            }
            let golden = root().join("fixed").join(&name);
            let result = fixed(path, &rules, &text);
            if std::env::var_os("UPDATE_FIXTURES").is_some() {
                std::fs::write(&golden, &result).expect("write golden");
            } else if golden.exists() {
                let wanted = std::fs::read_to_string(&golden).expect("golden").replace("\r\n", "\n");
                if wanted != result {
                    failures.push(format!("{name}: fixed output differs from fixtures/fixed/{name}"));
                }
            }
            (failures, covered)
        })
        .map(|(failures, covered)| (failures.join("\n"), covered))
        .collect();
    let mut failures = String::new();
    let mut covered = BTreeSet::new();
    for (failure, ids) in results {
        if !failure.is_empty() {
            failures.push_str(&failure);
            failures.push('\n');
        }
        covered.extend(ids);
    }
    assert!(failures.is_empty(), "\n{failures}");
    assert!(!covered.is_empty());
}

const PROJECT: &str = r#"<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <TargetFramework>net10.0</TargetFramework>
    <Nullable>enable</Nullable>
    <ImplicitUsings>enable</ImplicitUsings>
    <AllowUnsafeBlocks>true</AllowUnsafeBlocks>
    <TreatWarningsAsErrors>false</TreatWarningsAsErrors>
  </PropertyGroup>
  <ItemGroup><PackageReference Include="JetBrains.Annotations" Version="2025.2.4" /></ItemGroup>
</Project>
"#;

/// Compiler errors of every project below `dir`.
fn csc_tool() -> (String, Vec<String>) {
    let info = std::process::Command::new("dotnet").arg("--info").output().expect("dotnet runs");
    let text = String::from_utf8_lossy(&info.stdout).into_owned();
    let base = text.lines().find_map(|l| l.trim().strip_prefix("Base Path:")).map(str::trim).map(PathBuf::from).expect("dotnet SDK base path");
    let csc = base.join("Roslyn/bincore/csc.dll");
    let root = base.parent().and_then(Path::parent).expect("dotnet root");
    let pack = root.join("packs/Microsoft.NETCore.App.Ref");
    let version = std::fs::read_dir(&pack)
        .expect("reference pack")
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|v| v.starts_with("10."))
        .max_by_key(|v| v.split('.').filter_map(|p| p.parse::<u32>().ok()).collect::<Vec<_>>())
        .expect("net10 reference pack");
    let refs = pack.join(&version).join("ref/net10.0");
    let mut args = Vec::new();
    for entry in std::fs::read_dir(refs).expect("reference assemblies").flatten() {
        let p = entry.path();
        if p.extension().is_some_and(|e| e == "dll") {
            args.push(format!("-r:\"{}\"", p.display()));
        }
    }
    let analyzers = pack.join(&version).join("analyzers/dotnet/cs");
    if let Ok(entries) = std::fs::read_dir(analyzers) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension().is_some_and(|e| e == "dll") {
                args.push(format!("-analyzer:\"{}\"", p.display()));
            }
        }
    }
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from).expect("home");
    let package = home.join(".nuget/packages/jetbrains.annotations/2025.2.4/lib/netstandard2.0/JetBrains.Annotations.dll");
    if package.exists() {
        args.push(format!("-r:\"{}\"", package.display()));
    }
    (csc.display().to_string(), args)
}

fn compile_sources(csc: &str, dir: &Path, files: &[(String, PathBuf)], refs: &[String]) -> BTreeSet<String> {
    let rsp = dir.join("refs.rsp");
    std::fs::write(&rsp, refs.join("\n") + "\n").expect("write refs");
    let globals = dir.join("GlobalUsings.cs");
    std::fs::write(
        &globals,
        "global using System;\nglobal using System.Collections.Generic;\nglobal using System.IO;\nglobal using System.Linq;\nglobal using System.Net.Http;\nglobal using System.Threading;\nglobal using System.Threading.Tasks;\n",
    )
    .expect("write usings");
    let errors: Vec<String> = files
        .par_iter()
        .map(|(id, source)| {
            let out = dir.join(format!("{id}.dll"));
            let output = std::process::Command::new("dotnet")
                .args(["exec"])
                .arg(csc)
                .arg(format!("@{}", rsp.display()))
                .args(["-nologo", "-target:library", "-langversion:latest", "-nullable:enable", "-unsafe", "-define:DEBUG", "-define:TRACE"])
                .arg(format!("-out:{}", out.display()))
                .arg(&globals)
                .arg(source)
                .output()
                .expect("csc runs");
            let text = String::from_utf8_lossy(&output.stdout).into_owned();
            text.lines().filter(|l| l.contains(": error ")).map(|l| l.trim().to_string()).collect::<Vec<_>>()
        })
        .flatten()
        .collect();
    errors.into_iter().collect()
}

/// Applies all default fixes to `fixtures/compile`, whose files compile, and compiles the results with `csc`.
#[test]
#[ignore = "needs the .NET 10 SDK; run with `cargo test -- --ignored`"]
fn fixed_code_compiles() {
    let dir = std::env::temp_dir().join(format!("cslint-compile-{}", std::process::id()));
    let (csc, refs) = csc_tool();
    let mut original = Vec::new();
    let mut sources = Vec::new();
    for entry in std::fs::read_dir(root().join("compile")).expect("fixtures").flatten() {
        let name = entry.path().file_stem().expect("file name").to_string_lossy().into_owned();
        original.push((format!("before_{name}"), entry.path()));
        let text = std::fs::read_to_string(entry.path()).expect("readable fixture");
        for (level, safety) in [("safe", Safety::Safe), ("suggestion", Safety::Suggestion)] {
            let id = format!("{name}_{level}");
            let project = dir.join(&id);
            std::fs::create_dir_all(&project).expect("temp dir");
            std::fs::write(project.join(format!("{id}.csproj")), PROJECT).expect("write project");
            std::fs::write(project.join("Code.cs"), &text).expect("write source");
            sources.push((project, id, safety));
        }
    }
    assert!(!sources.is_empty());
    let before = compile_sources(&csc, &dir, &original, &refs);
    assert!(before.is_empty(), "fixtures do not compile:\n{before:#?}");

    let fixes: usize = sources
        .par_iter()
        .map(|(project, id, safety)| {
            let file = project.join("Code.cs");
            let mut settled = false;
            let mut count = 0;
            for _ in 0..50 {
                let arena = cslint_core::lint::Bump::new();
                let workspace = Workspace::load(&arena, &[project.join(format!("{id}.csproj"))], None).expect("project loads");
                let found = run(&workspace, &Config::default());
                let own: Vec<&Diagnostic> = found.iter().filter(|d| d.file.path.ends_with("Code.cs")).collect();
                let text = std::fs::read_to_string(&file).expect("readable source");
                let (next, applied) = fix::apply(text.trim_start_matches('\u{feff}'), &own, *safety);
                if applied == 0 {
                    settled = true;
                    break;
                }
                count += applied;
                std::fs::write(&file, next).expect("write fixed source");
            }
            assert!(settled, "{id}: fixes do not converge");
            count
        })
        .sum();
    assert!(fixes > 0);
    let fixed: Vec<(String, PathBuf)> = sources.iter().map(|(project, id, _)| (id.clone(), project.join("Code.cs"))).collect();
    let after = compile_sources(&csc, &dir, &fixed, &refs);
    assert!(after.is_empty(), "fixes broke the build:\n{after:#?}");
    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}
