//! Optional in-process CoreCLR hosting for running Roslyn analyzers.
//!
//! A small managed bridge is compiled at build time when a .NET SDK is present.
//! At runtime hostfxr from the installed .NET is loaded into this process and the
//! bridge runs as a managed application, so no `dotnet` child process is spawned.

use anyhow::{Context, Result, anyhow, bail};
use netcorehost::hostfxr::Hostfxr;
use netcorehost::pdcstring::PdCString;
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

const BRIDGE_DLL: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/Cslint.RoslynBridge.dll"));
const BRIDGE_CONFIG: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/Cslint.RoslynBridge.runtimeconfig.json"));

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub name: String,
    pub assembly_name: String,
    pub language_version: String,
    pub nullable: String,
    pub allow_unsafe: bool,
    pub analyze: bool,
    pub fix: bool,
    pub defines: Vec<String>,
    pub sources: Vec<PathBuf>,
    pub references: Vec<PathBuf>,
    pub dependencies: Vec<usize>,
    pub global_usings: Vec<String>,
    pub analyzers: Vec<PathBuf>,
    pub severities: FxHashMap<String, FxHashMap<String, String>>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Request {
    pub projects: Vec<Project>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TextEdit {
    pub start: u32,
    pub end: u32,
    pub new_text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Fix {
    pub edits: Vec<TextEdit>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Diagnostic {
    #[serde(default)]
    pub project: String,
    pub id: String,
    pub severity: String,
    pub message: String,
    #[serde(default)]
    pub file: String,
    #[serde(default)]
    pub line: u32,
    #[serde(default)]
    pub column: u32,
    #[serde(default)]
    pub end_line: u32,
    #[serde(default)]
    pub end_column: u32,
    #[serde(default)]
    pub fix: Option<Fix>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Output {
    #[serde(default)]
    pub diagnostics: Vec<Diagnostic>,
    #[serde(default)]
    pub warnings: Vec<String>,
}

/// Whether the bridge was compiled into this build.
pub fn available() -> bool {
    env!("CSLINT_BRIDGE_BUILT") == "1"
}

/// Runs the requested projects through the managed Roslyn analyzer bridge.
///
/// CoreCLR can only run one command-line application per process, so the work is
/// delegated to a child copy of this executable that hosts the installed CoreCLR
/// in-process. That keeps repeated runs (for example in a fix loop) working.
pub fn run(request: &Request) -> Result<Output> {
    if !available() {
        bail!("Roslyn analyzer support was not built into this binary (install a .NET SDK and rebuild)");
    }
    let unique = format!("{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
    let work = std::env::temp_dir().join(format!("csharp-lint-coreclr-{unique}"));
    std::fs::create_dir_all(&work).with_context(|| format!("creating {}", work.display()))?;
    let request_path = work.join("request.json");
    let response_path = work.join("response.json");
    std::fs::write(&request_path, serde_json::to_vec(request)?)?;
    let exe = std::env::current_exe().context("locating csharp-lint executable")?;
    let status = std::process::Command::new(&exe)
        .arg("--coreclr-host")
        .arg(&request_path)
        .arg(&response_path)
        .status()
        .with_context(|| format!("running {}", exe.display()));
    let result = (|| -> Result<Output> {
        status?;
        if !response_path.is_file() {
            bail!("CoreCLR host exited without writing a response");
        }
        let bytes = std::fs::read(&response_path)?;
        let output: Output = serde_json::from_slice(&bytes).context("parsing bridge response")?;
        Ok(output)
    })();
    let _ = std::fs::remove_dir_all(&work);
    result
}

/// Entry point for the child process that hosts CoreCLR directly.
pub fn host_files(request_path: &Path, response_path: &Path) -> i32 {
    let result = (|| -> Result<Output> {
        let request: Request = serde_json::from_slice(&std::fs::read(request_path)?).context("parsing bridge request")?;
        run_direct(&request)
    })();
    let output = match result {
        Ok(output) => output,
        Err(err) => Output { diagnostics: Vec::new(), warnings: vec![format!("{err:#}")] },
    };
    if let Err(err) = std::fs::write(response_path, serde_json::to_vec(&output).unwrap_or_default()) {
        eprintln!("error: writing bridge response: {err}");
        return 1;
    }
    0
}

/// Hosts CoreCLR in this process and runs the managed bridge once.
pub fn run_direct(request: &Request) -> Result<Output> {
    if !available() {
        bail!("Roslyn analyzer support was not built into this binary (install a .NET SDK and rebuild)");
    }
    let root = dotnet_root().context("no .NET installation found")?;
    let hostfxr = hostfxr_path(&root).context("no hostfxr found in the .NET installation")?;
    let (roslyn, format) = roslyn_dirs(&root).context("no .NET SDK with Roslyn found")?;
    let bridge = prepare_bridge(&roslyn, &format)?;

    let unique = format!("{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
    let work = std::env::temp_dir().join(format!("csharp-lint-coreclr-{unique}"));
    std::fs::create_dir_all(&work).with_context(|| format!("creating {}", work.display()))?;
    let request_path = work.join("request.json");
    let response_path = work.join("response.json");
    std::fs::write(&request_path, serde_json::to_vec(request)?)?;

    let result = (|| -> Result<Output> {
        let hostfxr = Hostfxr::load_from_path(&hostfxr).map_err(|e| anyhow!("loading hostfxr {}: {e}", hostfxr.display()))?;
        let app = PdCString::from_os_str(bridge.join("Cslint.RoslynBridge.dll")).map_err(|_| anyhow!("invalid bridge path"))?;
        let request_arg = PdCString::from_os_str(&request_path).map_err(|_| anyhow!("invalid request path"))?;
        let response_arg = PdCString::from_os_str(&response_path).map_err(|_| anyhow!("invalid response path"))?;
        let context = hostfxr
            .initialize_for_dotnet_command_line_with_args(app, [request_arg, response_arg].into_iter())
            .map_err(|e| anyhow!("initializing CoreCLR: {e}"))?;
        let exit = context.run_app();
        if !response_path.is_file() {
            bail!("CoreCLR bridge exited with {} without writing a response ({:?})", exit.value(), exit.as_hosting_exit_code());
        }
        let bytes = std::fs::read(&response_path)?;
        let output: Output = serde_json::from_slice(&bytes).context("parsing bridge response")?;
        Ok(output)
    })();
    let _ = std::fs::remove_dir_all(&work);
    result
}

static NEXT: AtomicU64 = AtomicU64::new(0);

fn version_key(name: &str) -> Vec<u64> {
    name.split(['-', '.']).map(|p| p.parse::<u64>().unwrap_or(0)).collect()
}

fn dir_names(dir: &Path) -> Vec<String> {
    std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect()
}

fn highest(dir: &Path, mut accept: impl FnMut(&str) -> bool) -> Option<PathBuf> {
    let mut names: Vec<(Vec<u64>, String)> = dir_names(dir).into_iter().filter(|n| accept(n)).map(|n| (version_key(&n), n)).collect();
    names.sort();
    names.pop().map(|(_, name)| dir.join(name))
}

fn dotnet_root() -> Option<PathBuf> {
    if let Some(root) = std::env::var_os("DOTNET_ROOT") {
        let root = PathBuf::from(root);
        if root.join("host").is_dir() {
            return Some(root);
        }
    }
    let exe = format!("dotnet{}", std::env::consts::EXE_SUFFIX);
    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            let candidate = dir.join(&exe);
            if candidate.is_file() {
                if let Some(parent) = candidate.parent() {
                    if parent.join("host").is_dir() {
                        return Some(parent.to_path_buf());
                    }
                }
            }
        }
    }
    let defaults: Vec<PathBuf> =
        ["/usr/share/dotnet", "/usr/local/share/dotnet", "/usr/lib/dotnet", "/opt/dotnet", "C:\\Program Files\\dotnet", "C:\\Program Files (x86)\\dotnet"]
            .into_iter()
            .map(PathBuf::from)
            .collect();
    defaults.into_iter().find(|p| p.join("host").is_dir())
}

fn hostfxr_path(root: &Path) -> Option<PathBuf> {
    let name = format!("{}hostfxr{}", std::env::consts::DLL_PREFIX, std::env::consts::DLL_SUFFIX);
    highest(&root.join("host/fxr"), |_| true).map(|dir| dir.join(&name)).filter(|p| p.is_file())
}

fn roslyn_dirs(root: &Path) -> Option<(PathBuf, PathBuf)> {
    let sdk = highest(&root.join("sdk"), |name| {
        let dir = root.join("sdk").join(name).join("Roslyn/bincore");
        dir.join("Microsoft.CodeAnalysis.dll").is_file() && dir.join("Microsoft.CodeAnalysis.CSharp.dll").is_file()
    })?;
    Some((sdk.join("Roslyn/bincore"), sdk.join("DotnetTools/dotnet-format")))
}

/// Roslyn analyzers that ship with the installed .NET SDK.
pub fn sdk_analyzers() -> Vec<PathBuf> {
    let Some(root) = dotnet_root() else { return Vec::new() };
    let Some(sdk) = highest(&root.join("sdk"), |name| root.join("sdk").join(name).join("Roslyn/bincore/csc.dll").is_file()) else {
        return Vec::new();
    };
    let dir = sdk.join("Sdks/Microsoft.NET.Sdk/analyzers");
    ["Microsoft.CodeAnalysis.NetAnalyzers.dll", "Microsoft.CodeAnalysis.CSharp.NetAnalyzers.dll"]
        .into_iter()
        .map(|name| dir.join(name))
        .filter(|p| p.is_file())
        .collect()
}

fn prepare_bridge(roslyn: &Path, format: &Path) -> Result<PathBuf> {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    roslyn.hash(&mut hasher);
    format.hash(&mut hasher);
    let dir = std::env::temp_dir().join(format!("csharp-lint-coreclr-bridge-{:x}", hasher.finish()));
    std::fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
    write_if_changed(&dir.join("Cslint.RoslynBridge.dll"), BRIDGE_DLL)?;
    write_if_changed(&dir.join("Cslint.RoslynBridge.runtimeconfig.json"), BRIDGE_CONFIG)?;
    let mut files = vec![
        (roslyn.join("Microsoft.CodeAnalysis.dll"), "Microsoft.CodeAnalysis.dll"),
        (roslyn.join("Microsoft.CodeAnalysis.CSharp.dll"), "Microsoft.CodeAnalysis.CSharp.dll"),
    ];
    for name in [
        "Microsoft.CodeAnalysis.Workspaces.dll",
        "Microsoft.CodeAnalysis.CSharp.Workspaces.dll",
        "Microsoft.CodeAnalysis.Features.dll",
        "Microsoft.CodeAnalysis.CSharp.Features.dll",
        "Microsoft.CodeAnalysis.Elfie.dll",
        "Microsoft.DiaSymReader.dll",
        "System.Reflection.MetadataLoadContext.dll",
        "Humanizer.dll",
        "System.Composition.AttributedModel.dll",
        "System.Composition.Convention.dll",
        "System.Composition.Hosting.dll",
        "System.Composition.Runtime.dll",
        "System.Composition.TypedParts.dll",
    ] {
        files.push((format.join(name), name));
    }
    for (src, name) in files {
        if !src.is_file() {
            let required = matches!(
                name,
                "Microsoft.CodeAnalysis.dll"
                    | "Microsoft.CodeAnalysis.CSharp.dll"
                    | "Microsoft.CodeAnalysis.Workspaces.dll"
                    | "Microsoft.CodeAnalysis.CSharp.Workspaces.dll"
                    | "System.Composition.AttributedModel.dll"
            );
            if required {
                bail!("{} is missing", src.display());
            }
            continue;
        }
        let dst = dir.join(name);
        if std::fs::metadata(&dst).map(|m| m.len()).ok() != std::fs::metadata(&src).map(|m| m.len()).ok() {
            let tmp = dst.with_extension(format!("tmp-{}", std::process::id()));
            std::fs::copy(&src, &tmp).with_context(|| format!("copying {}", src.display()))?;
            if std::fs::rename(&tmp, &dst).is_err() {
                let _ = std::fs::remove_file(&tmp);
                if !dst.is_file() {
                    bail!("could not write {}", dst.display());
                }
            }
        }
    }
    Ok(dir)
}

fn write_if_changed(path: &Path, bytes: &[u8]) -> Result<()> {
    if std::fs::read(path).is_ok_and(|old| old == bytes) {
        return Ok(());
    }
    let tmp = path.with_extension(format!("tmp-{}", std::process::id()));
    std::fs::write(&tmp, bytes).with_context(|| format!("writing {}", tmp.display()))?;
    if std::fs::rename(&tmp, path).is_err() {
        let _ = std::fs::remove_file(&tmp);
        if !path.is_file() {
            bail!("could not write {}", path.display());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_request_runs_through_the_bridge() {
        if !available() {
            return;
        }
        let output = run_direct(&Request::default()).unwrap();
        assert!(output.diagnostics.is_empty(), "{:?}", output.warnings);
    }
}
