//! Builds the small managed bridge that runs Roslyn analyzers.
//!
//! The bridge is compiled with the installed .NET SDK's Roslyn compiler. Without a
//! .NET SDK the crate still builds; analyzer execution then reports that it is
//! unavailable.

use anyhow::{Context, Result, bail};
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=bridge/Program.cs");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=DOTNET_ROOT");

    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
    let dll = out.join("Cslint.RoslynBridge.dll");
    let runtimeconfig = out.join("Cslint.RoslynBridge.runtimeconfig.json");
    match build(&out, &dll, &runtimeconfig) {
        Ok(()) => println!("cargo:rustc-env=CSLINT_BRIDGE_BUILT=1"),
        Err(err) => {
            // Missing .NET is fine: analyzer support is optional and reports a clear error at runtime.
            if missing_dotnet(&err) {
                std::fs::write(&dll, []).ok();
                std::fs::write(&runtimeconfig, "{}").ok();
                println!("cargo:rustc-env=CSLINT_BRIDGE_BUILT=0");
            } else {
                panic!("building Roslyn analyzer bridge: {err:#}");
            }
        }
    }
}

fn missing_dotnet(err: &anyhow::Error) -> bool {
    err.chain().any(|e| e.to_string().starts_with("no .NET"))
}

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

fn build(out: &Path, dll: &Path, runtimeconfig: &Path) -> Result<()> {
    let root = dotnet_root().context("no .NET installation found")?;
    let sdk =
        highest(&root.join("sdk"), |name| root.join("sdk").join(name).join("Roslyn/bincore/csc.dll").is_file()).context("no .NET SDK with Roslyn found")?;
    let csc = sdk.join("Roslyn/bincore/csc.dll");
    let roslyn = sdk.join("Roslyn/bincore");
    let format = sdk.join("DotnetTools/dotnet-format");
    let packs = root.join("packs/Microsoft.NETCore.App.Ref");
    let pack = highest(&packs, |name| name.starts_with("10.") || name.starts_with("11."))
        .or_else(|| highest(&packs, |_| true))
        .context("no .NET reference pack found")?;
    let tfm = dir_names(&pack.join("ref"))
        .into_iter()
        .filter(|n| n.starts_with("net"))
        .max_by_key(|n| version_key(n.trim_start_matches("net")))
        .context("reference pack has no TFM")?;
    let refs = pack.join("ref").join(&tfm);
    let dotnet = root.join(format!("dotnet{}", std::env::consts::EXE_SUFFIX));
    let dotnet = if dotnet.is_file() { dotnet } else { PathBuf::from("dotnet") };

    let mut rsp = String::new();
    rsp.push_str("-nologo\n-target:exe\n-langversion:latest\n-nullable:enable\n-optimize+\n-nowarn:CS1701,CS1702\n");
    rsp.push_str(&format!("-out:\"{}\"\n", dll.display()));
    for entry in std::fs::read_dir(&refs).with_context(|| format!("reading {}", refs.display()))?.flatten() {
        if entry.path().extension().is_some_and(|e| e == "dll") {
            rsp.push_str(&format!("-r:\"{}\"\n", entry.path().display()));
        }
    }
    for name in ["Microsoft.CodeAnalysis.dll", "Microsoft.CodeAnalysis.CSharp.dll"] {
        let path = roslyn.join(name);
        if !path.is_file() {
            bail!("{} is missing", path.display());
        }
        rsp.push_str(&format!("-r:\"{}\"\n", path.display()));
    }
    for name in ["Microsoft.CodeAnalysis.Workspaces.dll", "Microsoft.CodeAnalysis.CSharp.Workspaces.dll", "System.Composition.AttributedModel.dll"] {
        let path = format.join(name);
        if !path.is_file() {
            bail!("{} is missing", path.display());
        }
        rsp.push_str(&format!("-r:\"{}\"\n", path.display()));
    }
    rsp.push_str(&format!("\"{}\"\n", Path::new("bridge/Program.cs").canonicalize()?.display()));
    let rsp_path = out.join("bridge.rsp");
    std::fs::write(&rsp_path, rsp)?;

    let output = Command::new(&dotnet)
        .arg("exec")
        .arg(&csc)
        .arg(format!("@{}", rsp_path.display()))
        .output()
        .with_context(|| format!("running {}", dotnet.display()))?;
    if !output.status.success() {
        bail!("csc failed:\n{}\n{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    }

    let version = tfm.trim_start_matches("net");
    let runtime = format!(
        "{{\"runtimeOptions\":{{\"tfm\":\"net{version}\",\"framework\":{{\"name\":\"Microsoft.NETCore.App\",\"version\":\"{version}.0\"}},\"rollForward\":\"LatestMajor\"}}}}"
    );
    std::fs::write(runtimeconfig, runtime)?;
    Ok(())
}
