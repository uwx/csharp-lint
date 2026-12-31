//! `csharp-lint` — lint and fix C# with Roslyn and ReSharper rule ids.

mod output;

use anyhow::{Context, Result, bail};
use clap::{Args, Parser, Subcommand, ValueEnum};
use cslint_core::lint::config::Config;
use cslint_core::lint::{Bump, Diagnostic, REGISTRY, Safety, Session, Severity, fix, run_session, run_session_filtered};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[derive(Parser)]
#[command(name = "csharp-lint", version, about = "Lint and fix C# with Roslyn and ReSharper rules")]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
    #[command(flatten)]
    lint: LintArgs,
}

#[derive(Subcommand)]
enum Command {
    /// List known rules and whether they are implemented.
    Rules {
        /// Only rules that can report something today.
        #[arg(long)]
        implemented: bool,
        #[arg(long)]
        json: bool,
    },
    /// Print the JSON schema of the configuration file.
    Schema,
    /// Write a starter .csharplintrc.json to the current directory.
    Init,
}

#[derive(Args)]
struct LintArgs {
    /// Solutions, projects, directories or .cs files (default: current directory).
    #[arg(value_name = "PATH")]
    paths: Vec<PathBuf>,
    /// Configuration file; discovered from the current directory when omitted.
    #[arg(long, short = 'c')]
    config: Option<PathBuf>,
    /// Apply safe fixes.
    #[arg(long)]
    fix: bool,
    /// Also apply fixes that may change behavior.
    #[arg(long)]
    fix_suggestions: bool,
    /// Show fixes as a diff without writing files.
    #[arg(long)]
    diff: bool,
    /// Turn a rule off.
    #[arg(long, short = 'A', value_name = "RULE")]
    allow: Vec<String>,
    /// Report a rule as a warning.
    #[arg(long, short = 'W', value_name = "RULE")]
    warn: Vec<String>,
    /// Report a rule as an error.
    #[arg(long, short = 'D', value_name = "RULE")]
    deny: Vec<String>,
    /// Lowest severity to report: hint, suggestion, warning, error.
    #[arg(long, short = 'e', default_value = "suggestion")]
    severity: String,
    /// Fail when there are more warnings than this.
    #[arg(long)]
    max_warnings: Option<usize>,
    #[arg(long, short = 'f', value_enum, default_value_t = Format::Default)]
    format: Format,
    /// Write the report to a file instead of standard output.
    #[arg(long, short = 'o')]
    output: Option<PathBuf>,
    /// Target framework for multi-targeted projects.
    #[arg(long)]
    target_framework: Option<String>,
    /// Run Roslyn analyzers through the installed CoreCLR.
    #[arg(long)]
    analyzers: bool,
    /// Extra Roslyn analyzer assembly to run (implies --analyzers).
    #[arg(long = "analyzer", value_name = "PATH")]
    analyzer: Vec<PathBuf>,
}

#[derive(Clone, Copy, ValueEnum, PartialEq, Eq)]
pub enum Format {
    Default,
    Unix,
    Github,
    Json,
    Sarif,
    Xml,
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--coreclr-host") {
        let code = match (args.get(2), args.get(3)) {
            (Some(request), Some(response)) => cslint_core::lint::coreclr::host_files(Path::new(request), Path::new(response)),
            _ => 2,
        };
        std::process::exit(code);
    }
    cslint_core::init();
    let cli = Cli::parse();
    let result = match cli.command {
        Some(Command::Rules { implemented, json }) => rules(implemented, json),
        Some(Command::Init) => init(),
        Some(Command::Schema) => {
            println!("{:#}", cslint_core::lint::schema::schema());
            Ok(0)
        }
        None => with_deep_stack(|| lint(&cli.lint)),
    };
    std::process::exit(result.unwrap_or_else(|e| {
        eprintln!("error: {e:#}");
        2
    }));
}

/// Syntax trees are walked recursively, and a fluent chain of a thousand calls is a thousand levels deep.
/// The address space is only reserved; memory is used as far as a tree needs it.
fn with_deep_stack(run: impl FnOnce() -> Result<i32> + Send) -> Result<i32> {
    const STACK: usize = 256 << 20;
    rayon::ThreadPoolBuilder::new().stack_size(STACK).build()?.install(run)
}

fn rules(implemented: bool, json: bool) -> Result<i32> {
    let selected: Vec<_> = REGISTRY.rules.iter().filter(|r| !implemented || r.implemented()).collect();
    if json {
        let list: Vec<_> = selected
            .iter()
            .map(|r| {
                serde_json::json!({ "id": r.id, "source": r.source, "category": r.category, "severity": r.default.text(),
                    "upstreamFix": r.fixable, "implemented": r.implemented() })
            })
            .collect();
        println!("{}", serde_json::to_string_pretty(&list)?);
        return Ok(0);
    }
    for r in &selected {
        println!("{} {:<60} {:<12} {}", if r.implemented() { "x" } else { " " }, r.id, r.source, r.default.text());
    }
    let done = REGISTRY.rules.iter().filter(|r| r.implemented()).count();
    eprintln!("{done} of {} known rules implemented", REGISTRY.rules.len());
    Ok(0)
}

fn init() -> Result<i32> {
    let path = Path::new(".csharplintrc.json");
    if path.exists() {
        bail!("{} already exists", path.display());
    }
    std::fs::write(path, include_str!("template.json"))?;
    println!("wrote {}", path.display());
    Ok(0)
}

/// Ends the process while the arena is alive; freeing millions of symbols first would take seconds.
fn exit(code: i32) -> ! {
    std::process::exit(code)
}

fn lint(args: &LintArgs) -> Result<i32> {
    let paths = if args.paths.is_empty() { vec![PathBuf::from(".")] } else { args.paths.clone() };
    let mut config = match &args.config {
        Some(p) => Config::load(p)?,
        None => Config::discover(Path::new("."))?,
    };
    for (names, severity) in [(&args.allow, Severity::Off), (&args.warn, Severity::Warning), (&args.deny, Severity::Error)] {
        for name in names {
            let index = REGISTRY.index(name).with_context(|| format!("unknown rule `{name}`"))?;
            config.command_line.push((index, severity));
        }
    }
    if args.analyzers || !args.analyzer.is_empty() {
        config.analyzers_enabled = true;
    }
    for path in &args.analyzer {
        let resolved = path.canonicalize().with_context(|| format!("analyzer `{}`", path.display()))?;
        config.analyzer_paths.push(resolved);
    }
    for w in &config.warnings {
        eprintln!("warning: {w}");
    }
    if args.fix_suggestions {
        config.collect_analyzer_fixes = true;
    }
    let minimum = Severity::parse(&args.severity).with_context(|| format!("unknown severity `{}`", args.severity))?;
    let max = if args.fix_suggestions { Safety::Suggestion } else { Safety::Safe };
    let arena = Bump::new();
    let mut session = Session::load(&arena, &paths, args.target_framework.as_deref())?;
    for p in &session.workspace.problems {
        eprintln!("warning: {p}");
    }
    let mut found = run_session(&session, &config);
    found.retain(|d| d.severity >= minimum);
    if args.fix || args.fix_suggestions || args.diff {
        let mut total = 0;
        let mut fixer = Fixer::default();
        for _ in 0..50 {
            let (count, mut changed) = fixer.apply(&found, max, args.diff)?;
            total += count;
            if count == 0 || args.diff {
                break;
            }
            // Follow the fixes through the changed files and those that use them; the whole
            // solution, which takes much longer, only has to confirm that nothing is left.
            drop(found);
            for _ in 0..200 {
                session.reload(&changed)?;
                let only = session.with_users(&changed);
                let mut next = run_session_filtered(&session, &config, &only);
                next.retain(|d| d.severity >= minimum);
                let (count, next_changed) = fixer.apply(&next, max, false)?;
                total += count;
                changed = next_changed;
                if count == 0 {
                    break;
                }
            }
            if !changed.is_empty() {
                session.reload(&changed)?;
            }
            found = run_session(&session, &config);
            found.retain(|d| d.severity >= minimum);
        }
        for path in &fixer.settled {
            eprintln!("warning: some fixes in {} undo each other; stopped fixing it", path.display());
        }
        eprintln!("{total} fix(es) {}", if args.diff { "available" } else { "applied" });
        if args.diff {
            exit(i32::from(total > 0));
        }
    }
    let report = output::render(&found, args.format)?;
    match &args.output {
        Some(p) => std::fs::write(p, report).with_context(|| format!("writing {}", p.display()))?,
        None => print!("{report}"),
    }
    let errors = found.iter().filter(|d| d.severity == Severity::Error).count();
    let warnings = found.iter().filter(|d| d.severity == Severity::Warning).count();
    exit(i32::from(errors > 0 || args.max_warnings.is_some_and(|m| warnings > m)))
}

/// Writes fixes, and stops with a file whose fixes lead back to a text it already had.
#[derive(Default)]
struct Fixer {
    seen: HashMap<PathBuf, HashSet<u64>>,
    settled: BTreeSet<PathBuf>,
}

impl Fixer {
    fn is_new(&mut self, path: &Path, before: &str, after: &str) -> bool {
        let hash = |text: &str| {
            let mut hasher = std::hash::DefaultHasher::new();
            text.hash(&mut hasher);
            hasher.finish()
        };
        let seen = self.seen.entry(path.to_path_buf()).or_default();
        seen.insert(hash(before));
        let new = seen.insert(hash(after));
        if !new {
            self.settled.insert(path.to_path_buf());
        }
        new
    }

    /// Returns the number of fixes and the files they changed.
    fn apply(&mut self, found: &[Diagnostic], max: Safety, diff: bool) -> Result<(usize, Vec<PathBuf>)> {
        let mut by_file: BTreeMap<&Path, Vec<&Diagnostic>> = BTreeMap::new();
        for d in found.iter().filter(|d| d.fix.is_some() && !self.settled.contains(&d.file.path)) {
            by_file.entry(&d.file.path).or_default().push(d);
        }
        let mut total = 0;
        let mut changed = Vec::new();
        for (path, diagnostics) in by_file {
            let before = &diagnostics[0].file.text;
            let (after, count) = fix::apply(before, &diagnostics, max);
            if count == 0 || !self.is_new(path, before, &after) {
                continue;
            }
            total += count;
            changed.push(path.to_path_buf());
            if diff {
                let name = path.display().to_string();
                print!("{}", similar::TextDiff::from_lines(before.as_str(), after.as_str()).unified_diff().header(&name, &name));
            } else {
                std::fs::write(path, after).with_context(|| format!("writing {}", path.display()))?;
            }
        }
        Ok((total, changed))
    }
}
