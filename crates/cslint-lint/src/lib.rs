//! Rule registry, diagnostics, suppression and fixes: the public lint API.
pub use cslint_coreclr as coreclr;
pub use cslint_project as project;
pub use cslint_project::dotsettings;
pub use cslint_semantic as semantic;
pub use cslint_semantic::arena::Bump;
pub use cslint_syntax as syntax;
pub mod workspace;

pub mod analyzers;
pub mod config;
pub mod fix;
pub mod flow;
pub mod options;
pub mod schema;
mod suppress;
pub use suppress::next_code_line;
pub mod unity;
pub mod usage;
pub mod values;
pub mod whitespace;

use crate::semantic::bind::{Model, bind};
use crate::semantic::ty::Ty;
use crate::semantic::world::{Named, Project, UsingTarget, file_key};
use crate::syntax::{Kind, Node, SourceFile};
use crate::workspace::Workspace;
use config::{Config, Resolved};
use rayon::prelude::*;
use rustc_hash::{FxHashMap, FxHashSet};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::ops::Range;
use std::path::PathBuf;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Off,
    Hint,
    Suggestion,
    Warning,
    Error,
}

impl Severity {
    pub fn parse(text: &str) -> Option<Severity> {
        Some(match text.trim().to_ascii_lowercase().as_str() {
            "off" | "none" | "allow" | "do_not_show" => Severity::Off,
            "hint" | "silent" | "hidden" | "refactoring" => Severity::Hint,
            "suggestion" | "info" => Severity::Suggestion,
            "warn" | "warning" => Severity::Warning,
            "error" | "deny" => Severity::Error,
            _ => return None,
        })
    }
    pub fn text(self) -> &'static str {
        match self {
            Severity::Off => "off",
            Severity::Hint => "hint",
            Severity::Suggestion => "suggestion",
            Severity::Warning => "warning",
            Severity::Error => "error",
        }
    }
}

#[derive(Debug)]
pub struct Rule {
    pub id: String,
    /// `compiler`, `codestyle`, `netanalyzers`, `sdk` (analyzers of the .NET and ASP.NET Core packs) or `resharper`.
    pub source: String,
    pub category: String,
    pub default: Severity,
    /// The original tool ships a fix for this rule.
    pub fixable: bool,
}

#[derive(Deserialize)]
struct CatalogEntry {
    id: String,
    source: String,
    severity: String,
    category: Option<String>,
    fixable: bool,
    #[serde(default = "enabled")]
    enabled: bool,
}

fn enabled() -> bool {
    true
}

pub struct Registry {
    pub rules: Vec<Rule>,
    /// Lowercase id or alias to rule index.
    by_name: FxHashMap<String, usize>,
}

impl Rule {
    /// Whether some check reports this rule.
    pub fn implemented(&self) -> bool {
        is_implemented(&self.id)
    }
}

/// Ids of rules that have a check; before registration every known rule counts as implemented.
static IMPLEMENTED: std::sync::OnceLock<rustc_hash::FxHashSet<&'static str>> = std::sync::OnceLock::new();

pub fn set_implemented(ids: impl IntoIterator<Item = &'static str>) {
    let _ = IMPLEMENTED.set(ids.into_iter().collect());
}

pub fn is_implemented(id: &str) -> bool {
    IMPLEMENTED.get().is_none_or(|s| s.contains(id))
}

impl Registry {
    pub fn get(&self, name: &str) -> Option<&Rule> {
        self.index(name).map(|i| &self.rules[i])
    }
    pub fn index(&self, name: &str) -> Option<usize> {
        self.by_name.get(&name.to_ascii_lowercase()).copied()
    }
}

/// Every known rule, implemented or not.
pub static REGISTRY: LazyLock<Registry> = LazyLock::new(|| {
    let mut rules: Vec<Rule> = Vec::new();
    let mut by_name = FxHashMap::default();
    let catalogs = [include_str!("../../../catalog/roslyn.json"), include_str!("../../../catalog/resharper.json")];
    let mut aliases = Vec::new();
    for entry in catalogs.iter().flat_map(|c| serde_json::from_str::<Vec<CatalogEntry>>(c).unwrap_or_default()) {
        // ReSharper mirrors compiler warnings as `CSharpWarnings::CS0108,CS0114`.
        if let Some(codes) = entry.id.strip_prefix("CSharpWarnings::") {
            aliases.push((entry.id.clone(), codes.split(',').next().unwrap_or(codes).to_string()));
            continue;
        }
        let default = if entry.enabled { Severity::parse(&entry.severity).unwrap_or(Severity::Off) } else { Severity::Off };
        by_name.insert(entry.id.to_ascii_lowercase(), rules.len());
        rules.push(Rule { id: entry.id, source: entry.source, category: entry.category.unwrap_or_default(), default, fixable: entry.fixable });
    }
    for (alias, code) in aliases {
        if let Some(i) = by_name.get(&code.to_ascii_lowercase()).copied() {
            by_name.insert(alias.to_ascii_lowercase(), i);
        }
    }
    Registry { rules, by_name }
});

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Edit {
    pub range: Range<u32>,
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Safety {
    /// Preserves behavior; applied by `--fix`.
    Safe,
    /// Probably right but may change behavior; applied by `--fix-suggestions`.
    Suggestion,
}

#[derive(Clone, Debug, Serialize)]
pub struct Fix {
    pub safety: Safety,
    pub edits: Vec<Edit>,
}

/// A known catalog rule or one reported by a Roslyn analyzer at run time.
#[derive(Clone)]
pub enum RuleRef {
    Known(&'static Rule),
    Analyzer(std::sync::Arc<Rule>),
}

impl std::ops::Deref for RuleRef {
    type Target = Rule;
    fn deref(&self) -> &Rule {
        match self {
            RuleRef::Known(rule) => rule,
            RuleRef::Analyzer(rule) => rule,
        }
    }
}

#[derive(Clone)]
pub struct Diagnostic<'a> {
    pub rule: RuleRef,
    pub severity: Severity,
    pub file: &'a SourceFile,
    pub range: Range<u32>,
    pub message: String,
    pub fix: Option<Fix>,
}

pub struct Check {
    /// Rules this check can report.
    pub ids: &'static [&'static str],
    /// Node<'a> kinds that trigger it. Empty runs the check once after the others, with [`Ctx::raw_diagnostics`].
    pub kinds: &'static [Kind],
    pub run: for<'a, 'b> fn(&mut Ctx<'a, 'b>, Node<'a>),
}

/// What a check sees of the file being linted.
pub struct Ctx<'a, 'b> {
    pub run: u64,
    pub project: &'a Project<'a>,
    pub file: &'a SourceFile,
    pub model: &'b Model<'a>,
    models: &'b Models<'a>,
    pub usage: &'b usage::Usage<'a>,
    /// Uses in projects that depend on the selected ones.
    pub foreign: &'b usage::Usage<'a>,
    /// Empty without Unity.
    pub unity: &'b unity::Index<'a>,
    config: &'b Resolved,
    raw: &'b [Diagnostic<'a>],
    out: Vec<Diagnostic<'a>>,
}

impl<'a, 'b> Ctx<'a, 'b> {
    /// How many fixes of a rule this file has so far.
    pub fn fixes(&self, id: &str) -> usize {
        self.out.iter().filter(|d| d.rule.id == id && d.fix.as_ref().is_some_and(|f| !f.edits.is_empty())).count()
    }

    /// The bound model of any file of the project.
    pub fn model_of(&self, file: &'a SourceFile) -> Option<&'b Model<'a>> {
        self.models.get(&file_key(file))
    }

    /// Value of an `.editorconfig` style option, if the user set it.
    pub fn option(&self, key: &str) -> Option<&str> {
        debug_assert!(options::find(key).is_some(), "option {key} is missing from the table");
        self.config.option(key)
    }

    /// Whether another rule is reported in this file.
    pub fn enabled(&self, id: &str) -> bool {
        REGISTRY.index(id).is_some_and(|i| self.config.severity(i) > Severity::Off)
    }

    /// Diagnostics of the ordinary checks in this file, before suppressions. Empty for an ordinary check.
    pub fn raw_diagnostics(&self) -> &[Diagnostic<'a>] {
        self.raw
    }

    /// `dotnet_naming_*` settings, which have user-defined names.
    pub fn naming_option(&self, key: &str) -> Option<&str> {
        self.config.option(key)
    }

    pub fn naming_options(&self) -> impl Iterator<Item = &str> {
        self.config.option_names().filter(|k| k.starts_with("dotnet_naming_"))
    }

    /// Expression trees reject patterns, `?.` and other newer syntax.
    pub fn in_expression_tree(&self, node: Node<'a>) -> bool {
        node.ancestors().any(|a| {
            a.kind().is_lambda() && self.model.converted(a).is_named("System.Linq.Expressions", "Expression", 1)
                || a.is(Kind::QueryExpression) && self.project.implements(self.model.ty(a), "System.Linq", "IQueryable", 0).is_some()
        })
    }

    /// Restates the imports that make `ty` reachable by its simple name. A fix that starts relying on
    /// them carries these edits, so it cannot be applied together with one that removes an import.
    pub fn pin_imports(&self, ty: Ty<'a>) -> Vec<Edit> {
        let mut namespaces = Vec::new();
        let mut queue = vec![ty];
        while let Some(t) = queue.pop() {
            queue.extend(t.element());
            queue.extend(t.args().iter().copied());
            namespaces.extend(t.def().map(|d| d.namespace));
        }
        let scopes = self.project.scopes_of(self.file).iter().flat_map(|s| s.usings.get().into_iter().flatten());
        scopes
            .filter(|u| matches!(u.target, UsingTarget::Namespace(n) if namespaces.contains(&n)))
            .filter_map(|u| u.node)
            .map(|n| replace(n, n.text()))
            .collect()
    }

    /// Reports `id` unless it is configured off.
    pub fn report(&mut self, id: &str, at: impl Into<Span>, message: impl Into<String>) {
        self.push(id, at.into(), message.into(), None);
    }

    /// Like `report`, with the severity of a user-defined rule unless `id` itself is configured.
    pub fn report_at(&mut self, id: &str, at: impl Into<Span>, message: impl Into<String>, severity: Option<Severity>) {
        let before = self.out.len();
        self.report(id, at, message);
        if let (Some(d), Some(s)) = (self.out.get_mut(before), severity) {
            if d.severity == d.rule.default {
                d.severity = s;
            }
        }
    }

    /// `report_at` with a fix.
    pub fn report_fix_at(&mut self, id: &str, at: impl Into<Span>, message: impl Into<String>, severity: Option<Severity>, safety: Safety, edits: Vec<Edit>) {
        let before = self.out.len();
        self.report_at(id, at, message, severity);
        let edits = if self.project.shared.get().is_some_and(|s| s.contains(&self.file.path)) { vec![] } else { self.rooted(edits) };
        if let Some(d) = self.out.get_mut(before).filter(|_| !edits.is_empty()) {
            d.fix = Some(Fix { safety, edits });
        }
    }

    pub fn report_fix(&mut self, id: &str, at: impl Into<Span>, message: impl Into<String>, safety: Safety, edits: Vec<Edit>) {
        // Never drop a comment or directive the replacement does not carry over, and never let a `//`
        // comment swallow the code that follows it.
        let loses_trivia = edits.iter().any(|e| {
            let kept = |comment: &str| {
                e.text.find(comment).is_some_and(|at| {
                    let rest = &e.text[at + comment.len()..];
                    let after = if rest.is_empty() { &self.file.text[e.range.end as usize..] } else { rest };
                    !comment.starts_with("//") || after.is_empty() || after.starts_with(['\r', '\n'])
                })
            };
            self.file.comments_in(e.range.clone()).any(|c| !kept(self.file.slice(c.start..c.end)))
                || self.file.directives.iter().any(|d| d.start < e.range.end && d.end > e.range.start)
        });
        let shared = self.project.shared.get().is_some_and(|s| s.contains(&self.file.path));
        let edits = if loses_trivia || shared { vec![] } else { self.rooted(edits) };
        let fix = (!edits.is_empty()).then_some(Fix { safety, edits });
        self.push(id, at.into(), message.into(), fix);
    }

    /// Writes `global::System.X` for `System.X` where a namespace such as `App.System` hides the root one.
    fn rooted(&self, mut edits: Vec<Edit>) -> Vec<Edit> {
        const ROOT: &str = "System.";
        let starts = |text: &str| -> Vec<usize> {
            let part = |c: char| c.is_alphanumeric() || matches!(c, '_' | '.' | ':' | '@');
            text.match_indices(ROOT).map(|(at, _)| at).filter(|at| !text[..*at].ends_with(part)).collect()
        };
        for edit in &mut edits {
            let found = starts(&edit.text);
            if found.is_empty() || !self.hides_system(edit.range.start) {
                continue;
            }
            // The name may be part of a string, or code that means the nearer namespace.
            if edit.text.contains('"') || !starts(self.file.slice(edit.range.clone())).is_empty() {
                return vec![];
            }
            for at in found.into_iter().rev() {
                edit.text.insert_str(at, "global::");
            }
        }
        edits
    }

    fn hides_system(&self, offset: u32) -> bool {
        let mut node = self.file.root();
        while let Some(inner) = node.children().find(|c| c.start() <= offset && offset < c.end()) {
            node = inner;
        }
        let env = self.project.env(node, self.model.enclosing_type(node));
        !matches!(env.simple(self.file, "System", 0), None | Some(Named::Namespace("System")))
    }

    /// Like `report_fix` for edits that remove directives on purpose.
    pub fn report_directive_fix(&mut self, id: &str, at: impl Into<Span>, message: impl Into<String>, edits: Vec<Edit>) {
        self.push(id, at.into(), message.into(), Some(Fix { safety: Safety::Safe, edits }));
    }

    fn push(&mut self, id: &str, at: Span, message: String, fix: Option<Fix>) {
        let Some(index) = REGISTRY.index(id) else {
            debug_assert!(false, "unknown rule {id}");
            return;
        };
        let severity = self.config.severity(index);
        if severity > Severity::Off {
            // Rules that point at one byte may hit a longer character.
            let len = self.file.text.len() as u32;
            let mut range = at.0;
            range.start = range.start.min(len);
            range.end = range.end.clamp(range.start, len);
            while range.end < len && !self.file.text.is_char_boundary(range.end as usize) {
                range.end += 1;
            }
            self.out.push(Diagnostic { rule: RuleRef::Known(&REGISTRY.rules[index]), severity, file: self.file, range, message, fix });
        }
    }
}

pub struct Span(Range<u32>);
impl From<Node<'_>> for Span {
    fn from<'a>(n: Node<'a>) -> Self {
        Span(n.range())
    }
}
impl From<Range<u32>> for Span {
    fn from(r: Range<u32>) -> Self {
        Span(r)
    }
}

pub fn replace<'a>(node: Node<'a>, text: impl Into<String>) -> Edit {
    Edit { range: node.range(), text: text.into() }
}

pub fn delete(range: Range<u32>) -> Edit {
    Edit { range, text: String::new() }
}

pub fn insert(at: u32, text: impl Into<String>) -> Edit {
    Edit { range: at..at, text: text.into() }
}

/// Lints every selected file. Results are ordered by path and position.
static RUN: AtomicU64 = AtomicU64::new(0);

pub fn run_with<'a>(workspace: &Workspace<'a>, config: &Config, checks: &[&'static Check]) -> Vec<Diagnostic<'a>> {
    run_with_filtered(workspace, config, checks, None)
}

pub fn run_with_filtered<'a>(workspace: &Workspace<'a>, config: &Config, checks: &[&'static Check], only: Option<&HashSet<PathBuf>>) -> Vec<Diagnostic<'a>> {
    let files: Vec<_> = workspace.observed().flat_map(|p| p.files.iter().map(move |f| (p, *f))).collect();
    let (models, usages) = bind_files(files).into_iter().map(|(k, m, u)| ((k, m), (k, u))).unzip();
    run_cached(workspace, config, checks, &models, &usages, only)
}

type Models<'a> = FxHashMap<usize, Model<'a>>;
type Usages<'a> = FxHashMap<usize, usage::Usage<'a>>;

fn bind_files<'a>(files: Vec<(&'a Project<'a>, &'a SourceFile)>) -> Vec<(usize, Model<'a>, usage::Usage<'a>)> {
    let mut projects: Vec<_> = files.iter().map(|(p, _)| *p).collect();
    projects.dedup_by(|a, b| std::ptr::eq(*a, *b));
    let bound = files
        .into_par_iter()
        .map(|(p, f)| {
            let model = bind(p, f);
            let usage = usage::Usage::collect(&model);
            (file_key(f), model, usage)
        })
        .collect();
    projects.iter().for_each(|p| p.settle_usings());
    bound
}

fn run_cached<'a>(
    workspace: &Workspace<'a>,
    config: &Config,
    checks: &[&'static Check],
    models: &Models<'a>,
    usages: &Usages<'a>,
    only: Option<&HashSet<PathBuf>>,
) -> Vec<Diagnostic<'a>> {
    let run = RUN.fetch_add(1, Ordering::Relaxed) + 1;
    let mut files: Vec<(&'a Project<'a>, &'a SourceFile)> = workspace
        .selected()
        .flat_map(|p| p.files.iter().map(move |f| (p, *f)))
        .filter(|(_, f)| only.is_none_or(|o| o.contains(&f.path)) && !f.generated && workspace.includes(f) && !config.ignores(&f.path))
        .collect();
    files.sort_by(|a, b| a.1.path.cmp(&b.1.path));
    let count = |selected: bool| {
        models
            .par_iter()
            .filter(|(_, m)| workspace.is_selected(m.project) == selected)
            .filter_map(|(k, _)| usages.get(k))
            .fold(usage::Usage::default, usage::Usage::merge)
            .reduce(usage::Usage::default, |a, b| a.merge(&b))
    };
    let (mut usage, mut foreign) = (count(true), count(false));
    usage.spread_bindings();
    foreign.spread_bindings();
    let unity = if workspace.selected().any(unity::is_unity) { unity::Index::collect(models.values()) } else { unity::Index::default() };
    // A file that several projects compile is reported once.
    let same_file: Vec<_> = files.chunk_by(|a, b| a.1.path == b.1.path).collect();
    let mut out: Vec<Diagnostic> = same_file
        .par_iter()
        .flat_map_iter(|group| {
            let bound = group.iter().filter_map(|(p, f)| Some((p, models.get(&file_key(f))?)));
            let mut found: Vec<Diagnostic> = bound.flat_map(|(p, m)| lint_file(run, p, m, models, &usage, &foreign, &unity, config, checks)).collect();
            found.sort_by(|a, b| (a.range.start, &a.rule.id).cmp(&(b.range.start, &b.rule.id)));
            found.dedup_by(|a, b| a.range == b.range && a.rule.id == b.rule.id);
            found
        })
        .collect();
    if config.analyzers_enabled {
        out.extend(analyzers::run(workspace, config, &out, models));
        out.sort_by(|a, b| (&a.file.path, a.range.start, &a.rule.id).cmp(&(&b.file.path, b.range.start, &b.rule.id)));
        out.dedup_by(|a, b| a.file.path == b.file.path && a.range == b.range && a.rule.id == b.rule.id);
    }
    out
}

/// A workspace with cached per-file models, reused by incremental fix passes.
pub struct Session<'a> {
    pub workspace: Workspace<'a>,
    models: Models<'a>,
    usages: Usages<'a>,
    bound: FxHashSet<usize>,
}

impl<'a> Session<'a> {
    pub fn load(arena: &'a Bump<'a>, inputs: &[PathBuf], framework: Option<&str>) -> anyhow::Result<Self> {
        let workspace = Workspace::load(arena, inputs, framework)?;
        let mut session = Self { workspace, models: Models::default(), usages: Usages::default(), bound: FxHashSet::default() };
        session.sync_models();
        Ok(session)
    }

    fn sync_models(&mut self) {
        let project_key = |p: &Project<'a>| std::ptr::from_ref(p).addr();
        let observed: Vec<&'a Project<'a>> = self.workspace.observed().collect();
        let live: FxHashSet<usize> = observed.iter().flat_map(|p| p.files.iter().map(|f| file_key(f))).collect();
        self.models.retain(|k, _| live.contains(k));
        self.usages.retain(|k, _| live.contains(k));
        let fresh = observed.iter().filter(|p| !self.bound.contains(&project_key(p)));
        let files: Vec<_> = fresh.flat_map(|p| p.files.iter().map(move |f| (*p, *f))).collect();
        self.bound = observed.iter().map(|p| project_key(p)).collect();
        for (key, model, usage) in bind_files(files) {
            self.models.insert(key, model);
            self.usages.insert(key, usage);
        }
    }

    pub fn reload(&mut self, changed: &[PathBuf]) -> anyhow::Result<()> {
        self.workspace = self.workspace.reload(changed)?;
        self.sync_models();
        Ok(())
    }

    /// The files, and those that use something declared in them.
    pub fn with_users(&self, files: &[PathBuf]) -> HashSet<PathBuf> {
        let mut all: HashSet<PathBuf> = files.iter().cloned().collect();
        let keys: FxHashSet<usize> = self.models.iter().filter(|(_, m)| all.contains(&m.file.path)).map(|(k, _)| *k).collect();
        let users: Vec<PathBuf> =
            self.models.par_iter().filter(|(k, _)| self.usages.get(k).is_some_and(|u| u.touches(&keys))).map(|(_, m)| m.file.path.clone()).collect();
        all.extend(users);
        all
    }

    pub fn run(&self, config: &Config, checks: &[&'static Check]) -> Vec<Diagnostic<'a>> {
        run_cached(&self.workspace, config, checks, &self.models, &self.usages, None)
    }

    pub fn run_filtered(&self, config: &Config, checks: &[&'static Check], only: &HashSet<PathBuf>) -> Vec<Diagnostic<'a>> {
        run_cached(&self.workspace, config, checks, &self.models, &self.usages, Some(only))
    }
}

fn lint_file<'a>(
    run: u64,
    project: &'a Project<'a>,
    model: &Model<'a>,
    models: &Models<'a>,
    usage: &usage::Usage<'a>,
    foreign: &usage::Usage<'a>,
    unity: &unity::Index<'a>,
    config: &Config,
    checks: &[&'static Check],
) -> Vec<Diagnostic<'a>> {
    let file = model.file;
    let resolved = config.resolve(&file.path, project);
    // Checks whose rules are all off cost nothing.
    let mut dispatch: FxHashMap<Kind, Vec<&Check>> = FxHashMap::default();
    for check in checks.iter().copied() {
        let on = check.ids.iter().any(|id| REGISTRY.index(id).is_some_and(|i| resolved.severity(i) > Severity::Off));
        if on {
            check.kinds.iter().for_each(|k| dispatch.entry(*k).or_default().push(check));
        }
    }
    let post: Vec<&Check> = checks
        .iter()
        .copied()
        .filter(|c| c.kinds.is_empty() && c.ids.iter().any(|id| REGISTRY.index(id).is_some_and(|i| resolved.severity(i) > Severity::Off)))
        .collect();
    if dispatch.is_empty() && post.is_empty() {
        return Vec::new();
    }
    let mut ctx = Ctx { run, project, file, model, models, usage, foreign, unity, config: &resolved, raw: &[], out: Vec::new() };
    for node in file.root().walk() {
        for check in dispatch.get(&node.kind()).into_iter().flatten() {
            // Broken syntax makes every conclusion about the node unreliable.
            if node.is(Kind::CompilationUnit) || file.errors.is_empty() || !node.has_error() {
                (check.run)(&mut ctx, node);
            }
        }
    }
    let raw = ctx.out.clone();
    for check in post {
        let mut post_ctx = Ctx { run, project, file, model, models, usage, foreign, unity, config: &resolved, raw: &raw, out: Vec::new() };
        (check.run)(&mut post_ctx, file.root());
        ctx.out.extend(post_ctx.out);
    }
    let mut suppressions = suppress::collect(file);
    suppressions.add_attributes(model);
    let mut out = ctx.out;
    out.retain(|d| !suppressions.covers(d));
    if out.iter().any(|d| d.rule.id.ends_with(".Global")) {
        let quiet = quiet_members(file);
        out.retain(|d| !d.rule.id.ends_with(".Global") || quiet.binary_search_by(|q| compare(q, d.range.start)).is_err());
    }
    out
}

fn compare(range: &std::ops::Range<u32>, at: u32) -> std::cmp::Ordering {
    if range.end <= at {
        std::cmp::Ordering::Less
    } else if range.start > at {
        std::cmp::Ordering::Greater
    } else {
        std::cmp::Ordering::Equal
    }
}

/// Members that follow a nested type in the same declaration, in source order. ReSharper's solution-wide
/// inspections stop looking at a type there, although they go on with the types nested in it.
fn quiet_members<'a>(file: &'a SourceFile) -> Vec<std::ops::Range<u32>> {
    let nested = |n: Node<'a>| n.kind().is_type_declaration() || n.is(Kind::DelegateDeclaration);
    let mut quiet = Vec::new();
    for ty in file.root().walk().filter(|n| n.kind().is_type_declaration()) {
        let members =
            ty.descendants().filter(|n| (nested(*n) || n.kind().is_member_declaration()) && n.ancestors().find(|a| a.kind().is_type_declaration()) == Some(ty));
        quiet.extend(members.skip_while(|n| !nested(*n)).filter(|n| !nested(*n)).map(Node::range));
    }
    quiet.sort_unstable_by_key(|r| r.start);
    quiet
}
