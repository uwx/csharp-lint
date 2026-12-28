//! Compares `csharp-lint --format xml` with an `inspectcode --format=Xml` report.
//!
//! Only rules csharp-lint implements are compared; findings match on rule, file and line.

use anyhow::{Context, Result};
use clap::Parser;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(name = "cslint-verify", about = "Measure csharp-lint against a ReSharper report")]
struct Cli {
    /// Report written by `csharp-lint -e hint -f xml`.
    ours: PathBuf,
    /// Report written by `inspectcode -e=HINT -f=Xml`.
    theirs: PathBuf,
    /// Output of `csharp-lint rules --json`.
    rules: PathBuf,
    /// Differences to print per rule.
    #[arg(long, default_value_t = 3)]
    examples: usize,
}

type Finding = (String, u32);

fn attribute<'a>(line: &'a str, name: &str) -> Option<&'a str> {
    let start = line.find(&format!(" {name}=\""))? + name.len() + 3;
    line[start..].split('"').next()
}

fn load(path: &Path) -> Result<BTreeMap<String, BTreeSet<Finding>>> {
    let text = std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let mut out: BTreeMap<String, BTreeSet<Finding>> = BTreeMap::new();
    for line in text.lines().filter(|l| l.trim_start().starts_with("<Issue ")) {
        let (Some(id), Some(file)) = (attribute(line, "TypeId"), attribute(line, "File")) else { continue };
        // ReSharper omits the line for findings on the first one.
        let number = attribute(line, "Line").and_then(|l| l.parse().ok()).unwrap_or(1);
        let id = id.strip_prefix("CSharpWarnings::").map_or(id, |c| c.split(',').next().unwrap_or(c));
        let name = file.replace('\\', "/");
        let name = name.rsplit('/').next().unwrap_or(&name).to_string();
        out.entry(id.to_string()).or_default().insert((name, number));
    }
    Ok(out)
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let (ours, theirs) = (load(&cli.ours)?, load(&cli.theirs)?);
    let rules: Vec<serde_json::Value> = serde_json::from_str(&std::fs::read_to_string(&cli.rules)?)?;
    let empty = BTreeSet::new();
    let (mut matched, mut extra, mut missed) = (0, 0, 0);
    let mut implemented = BTreeSet::new();
    for rule in rules.iter().filter(|r| r["implemented"] == true) {
        let id = rule["id"].as_str().unwrap_or("");
        implemented.insert(id);
        // inspectcode does not run the code-style analyzers or repeat most compiler ids.
        if rule["source"] != "resharper" && !theirs.contains_key(id) {
            continue;
        }
        let (a, b) = (ours.get(id).unwrap_or(&empty), theirs.get(id).unwrap_or(&empty));
        let both = a.intersection(b).count();
        matched += both;
        extra += a.len() - both;
        missed += b.len() - both;
        if a != b {
            println!("{id}: {both} matched, {} extra, {} missed", a.len() - both, b.len() - both);
            a.difference(b).take(cli.examples).for_each(|(f, l)| println!("  extra  {f}:{l}"));
            b.difference(a).take(cli.examples).for_each(|(f, l)| println!("  missed {f}:{l}"));
        }
    }
    let gap: usize = theirs.iter().filter(|(id, _)| !implemented.contains(id.as_str())).map(|(_, f)| f.len()).sum();
    println!("implemented rules: {matched} matched, {extra} extra, {missed} missed");
    println!("{gap} ReSharper findings come from rules that are not implemented, most frequent first:");
    let mut pending: Vec<_> = theirs.iter().filter(|(id, _)| !implemented.contains(id.as_str())).collect();
    pending.sort_by_key(|(_, f)| std::cmp::Reverse(f.len()));
    pending.iter().take(40).for_each(|(id, f)| println!("  {:>5} {id}", f.len()));
    Ok(())
}
