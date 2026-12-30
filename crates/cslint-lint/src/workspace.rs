//! Loads solutions, projects, directories and loose files into declared projects.

use crate::project::{self, ProjectInfo};
use crate::semantic::declare;
use crate::semantic::world::{Project, World};
use crate::syntax::SourceFile;
use anyhow::{Context, Result, bail};
use cslint_semantic::arena::Bump;
use rayon::prelude::*;
use rustc_hash::{FxHashMap, FxHashSet};
use std::path::{Path, PathBuf};

pub struct Workspace<'a> {
    pub arena: &'a Bump<'a>,
    /// Dependencies come before the projects that reference them.
    pub projects: Vec<&'a Project<'a>>,
    /// Projects named by the user; the others were only loaded as references.
    pub roots: FxHashSet<PathBuf>,
    /// Projects of the surrounding solution that reference a root. They are not reported on, but a
    /// fix must not break them.
    pub dependents: FxHashSet<PathBuf>,
    /// Restricts reporting to these files or directories; empty means everything.
    pub filter: Vec<PathBuf>,
    pub problems: Vec<String>,
}

/// Declares projects level by level; those of one level do not depend on each other.
fn declare_levels<'a, K: Eq + std::hash::Hash + Send + Sync, T: Send>(
    mut pending: Vec<(usize, K, T)>,
    declared: &mut FxHashMap<K, &'a Project<'a>>,
    build: impl Fn(T, &FxHashMap<K, &'a Project<'a>>) -> Result<&'a Project<'a>> + Sync,
) -> Result<()> {
    pending.sort_by_key(|(level, ..)| *level);
    let mut pending = pending.into_iter().peekable();
    while let Some(level) = pending.peek().map(|(level, ..)| *level) {
        let batch: Vec<_> = std::iter::from_fn(|| pending.next_if(|(l, ..)| *l == level)).collect();
        let done = batch.into_par_iter().map(|(_, key, item)| Ok((key, build(item, declared)?))).collect::<Result<Vec<_>>>()?;
        declared.extend(done);
    }
    Ok(())
}

fn absolute(path: &Path) -> Result<PathBuf> {
    match path.canonicalize() {
        Ok(p) => Ok(project::clean_path(p)),
        Err(e) => bail!("{}: {e}", path.display()),
    }
}

fn extension(path: &Path) -> String {
    path.extension().map_or(String::new(), |e| e.to_string_lossy().to_ascii_lowercase())
}

fn projects_in(dir: &Path, wanted: &str) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> =
        std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| wanted.split('|').any(|w| extension(p) == w)).collect();
    found.sort();
    found
}

/// Closest ancestor directory with a project that compiles `file`.
fn owning_project(file: &Path) -> Option<PathBuf> {
    file.ancestors().skip(1).find_map(|d| projects_in(d, "csproj").into_iter().next())
}

impl<'a> Workspace<'a> {
    pub fn load(arena: &'a Bump<'a>, inputs: &[PathBuf], framework: Option<&str>) -> Result<Workspace<'a>> {
        let mut roots: Vec<PathBuf> = Vec::new();
        let mut loose: Vec<PathBuf> = Vec::new();
        let mut filter = Vec::new();
        let mut problems = Vec::new();
        for input in inputs {
            let path = absolute(input)?;
            match extension(&path).as_str() {
                "sln" | "slnx" => roots.extend(project::solution_projects(&path)?),
                "csproj" => roots.push(path),
                "cs" => {
                    match owning_project(&path) {
                        Some(p) => roots.push(p),
                        None => loose.push(path.clone()),
                    }
                    filter.push(path);
                }
                _ if path.is_dir() => {
                    let solutions = projects_in(&path, "sln|slnx");
                    let before = roots.len();
                    if let Some(s) = solutions.first() {
                        roots.extend(project::solution_projects(s)?);
                    }
                    if roots.len() == before {
                        roots.extend(walk(&path, "csproj"));
                    }
                    if roots.len() == before {
                        // A directory inside a project, or a bare pile of files.
                        match owning_project(&path.join("x")) {
                            Some(p) => {
                                roots.push(p);
                                filter.push(path);
                            }
                            None => loose.extend(walk(&path, "cs")),
                        }
                    }
                }
                _ => bail!("{}: expected a solution, project, directory or .cs file", input.display()),
            }
        }

        // Evaluate the reference closure breadth-first.
        let mut infos: FxHashMap<PathBuf, ProjectInfo> = FxHashMap::default();
        let mut failed: FxHashSet<PathBuf> = FxHashSet::default();
        let mut pending: Vec<PathBuf> = roots.iter().filter_map(|p| absolute(p).ok()).collect();
        let root_set: FxHashSet<PathBuf> = pending.iter().cloned().collect();
        let siblings: Vec<PathBuf> = pending.iter().filter_map(|p| solution_of(p)).flatten().collect();
        pending.extend(siblings);
        while !pending.is_empty() {
            pending.sort();
            pending.dedup();
            let loaded: Vec<_> = pending.par_iter().map(|p| (p.clone(), project::load(p, framework))).collect();
            pending.clear();
            for (path, info) in loaded {
                match info {
                    Ok(mut info) => {
                        info.project_references = info.project_references.iter().filter_map(|p| absolute(p).ok()).collect();
                        pending.extend(info.project_references.iter().cloned());
                        infos.insert(path, info);
                    }
                    Err(e) => {
                        problems.push(format!("{e:#}"));
                        failed.insert(path);
                    }
                }
            }
            pending.retain(|p| !infos.contains_key(p) && !failed.contains(p));
        }
        // Keep the roots, what they need, and what needs them.
        let dependents: FxHashSet<PathBuf> = infos.keys().filter(|p| !root_set.contains(*p) && reaches(p, &root_set, &infos)).cloned().collect();
        let mut needed = Vec::new();
        let mut kept = FxHashSet::default();
        for p in root_set.iter().chain(&dependents) {
            visit(p, &infos, &mut kept, &mut needed);
        }
        infos.retain(|p, _| kept.contains(p));
        let mut order = Vec::new();
        let mut visited = FxHashSet::default();
        let mut keys: Vec<&PathBuf> = infos.keys().collect();
        keys.sort();
        for key in keys {
            visit(key, &infos, &mut visited, &mut order);
        }

        // All projects share one world, so types agree across project references.
        let mut all: Vec<PathBuf> = infos.values().flat_map(|i| i.references.iter().cloned()).collect();
        let loose_dir = loose.first().and_then(|f| f.parent()).map(Path::to_path_buf);
        let ad_hoc = loose_dir.map(|dir| project::ad_hoc(&dir, loose));
        all.extend(ad_hoc.iter().flat_map(|i| i.references.iter().cloned()));
        all.sort();
        all.dedup();
        let world = World::load(arena, &all);

        let mut parsed: FxHashMap<PathBuf, Vec<&'a SourceFile>> = infos.par_iter().map(|(path, info)| (path.clone(), parse(arena, info))).collect();
        let mut levels: FxHashMap<PathBuf, usize> = FxHashMap::default();
        let mut pending = Vec::new();
        for path in &order {
            let Some(info) = infos.remove(path) else { continue };
            let level = info.project_references.iter().filter_map(|p| levels.get(p)).max().map_or(0, |l| l + 1);
            levels.insert(path.clone(), level);
            pending.push((level, path.clone(), (info, parsed.remove(path).unwrap_or_default())));
        }
        let mut declared: FxHashMap<PathBuf, &'a Project<'a>> = FxHashMap::default();
        declare_levels(pending, &mut declared, |(info, files), declared| {
            let mut dependencies: Vec<&'a Project<'a>> = Vec::new();
            for direct in info.project_references.iter().filter_map(|p| declared.get(p)) {
                for p in direct.projects.iter().copied().chain([*direct]) {
                    if !dependencies.iter().any(|d| std::ptr::eq(*d, p)) {
                        dependencies.push(p);
                    }
                }
            }
            Ok(declare::declare(info, files, dependencies, world))
        })?;
        let mut projects: Vec<&'a Project<'a>> = order.iter().filter_map(|p| declared.get(p).copied()).collect();
        if let Some(info) = ad_hoc {
            let files = parse(arena, &info);
            projects.push(declare::declare(info, files, Vec::new(), world));
        }
        let mut counts: FxHashMap<PathBuf, usize> = FxHashMap::default();
        for p in &projects {
            for f in &p.files {
                *counts.entry(f.path.clone()).or_default() += 1;
            }
        }
        let shared: FxHashSet<PathBuf> = counts.into_iter().filter(|(_, n)| *n > 1).map(|(p, _)| p).collect();
        for p in projects.iter().filter(|p| p.shared.get().is_none()) {
            let _ = p.shared.set(shared.clone());
        }
        Ok(Workspace { arena, projects, roots: root_set, dependents, filter, problems })
    }

    /// Reuses unchanged projects and re-declares only projects touched by a fix pass.
    pub fn reload(&self, changed: &[PathBuf]) -> Result<Workspace<'a>> {
        let changed: FxHashSet<&Path> = changed.iter().map(PathBuf::as_path).collect();
        if changed.is_empty() {
            return Ok(Workspace {
                arena: self.arena,
                projects: self.projects.clone(),
                roots: self.roots.clone(),
                dependents: self.dependents.clone(),
                filter: self.filter.clone(),
                problems: self.problems.clone(),
            });
        }
        let ptr = |p: &Project<'a>| p as *const Project<'a> as usize;
        let mut affected: FxHashSet<usize> = FxHashSet::default();
        for p in &self.projects {
            if p.files.iter().any(|f| changed.contains(f.path.as_path())) {
                affected.insert(ptr(p));
            }
        }
        for p in &self.projects {
            if p.projects.iter().any(|d| affected.contains(&ptr(d))) {
                affected.insert(ptr(p));
            }
        }
        let mut levels: FxHashMap<usize, usize> = FxHashMap::default();
        let mut pending = Vec::new();
        for p in self.projects.iter().filter(|p| affected.contains(&ptr(p))) {
            let level = p.projects.iter().filter_map(|d| levels.get(&ptr(d))).max().map_or(0, |l| l + 1);
            levels.insert(ptr(p), level);
            pending.push((level, ptr(p), *p));
        }
        let mut mapped: FxHashMap<usize, &'a Project<'a>> = FxHashMap::default();
        declare_levels(pending, &mut mapped, |p, mapped| {
            let files = p
                .files
                .par_iter()
                .map(|f| -> Result<&'a SourceFile> {
                    if !changed.contains(f.path.as_path()) {
                        return Ok(*f);
                    }
                    let text = std::fs::read_to_string(&f.path).with_context(|| format!("reading {}", f.path.display()))?;
                    Ok(self.arena.alloc(SourceFile::parse(f.path.clone(), text, &p.info.defines)))
                })
                .collect::<Result<Vec<_>>>()?;
            let dependencies = p.projects.iter().map(|d| *mapped.get(&ptr(d)).unwrap_or(d)).collect();
            Ok(declare::declare(p.info.clone(), files, dependencies, p.world))
        })?;
        let projects: Vec<&'a Project<'a>> = self.projects.iter().map(|p| *mapped.get(&ptr(p)).unwrap_or(p)).collect();
        let mut counts: FxHashMap<PathBuf, usize> = FxHashMap::default();
        for p in &projects {
            for f in &p.files {
                *counts.entry(f.path.clone()).or_default() += 1;
            }
        }
        let shared: FxHashSet<PathBuf> = counts.into_iter().filter(|(_, n)| *n > 1).map(|(p, _)| p).collect();
        for p in projects.iter().filter(|p| p.shared.get().is_none()) {
            let _ = p.shared.set(shared.clone());
        }
        Ok(Workspace {
            arena: self.arena,
            projects,
            roots: self.roots.clone(),
            dependents: self.dependents.clone(),
            filter: self.filter.clone(),
            problems: self.problems.clone(),
        })
    }

    /// Projects whose files should be reported.
    pub fn selected(&self) -> impl Iterator<Item = &'a Project<'a>> + '_ {
        self.projects.iter().copied().filter(|p| self.is_selected(p))
    }

    pub fn is_selected(&self, project: &Project<'a>) -> bool {
        project.info.path.as_ref().is_none_or(|p| self.roots.contains(p))
    }

    /// Selected projects and their dependents.
    pub fn observed(&self) -> impl Iterator<Item = &'a Project<'a>> + '_ {
        self.projects.iter().copied().filter(|p| p.info.path.as_ref().is_none_or(|p| self.roots.contains(p) || self.dependents.contains(p)))
    }

    pub fn includes(&self, file: &SourceFile) -> bool {
        self.filter.is_empty() || self.filter.iter().any(|f| file.path.starts_with(f))
    }
}

/// All projects of the closest solution that lists `project`.
fn solution_of(project: &Path) -> Option<Vec<PathBuf>> {
    project.ancestors().skip(1).flat_map(|d| projects_in(d, "sln|slnx")).find_map(|s| {
        let listed: Vec<PathBuf> = project::solution_projects(&s).ok()?.iter().filter_map(|p| absolute(p).ok()).collect();
        listed.iter().any(|p| p == project).then_some(listed)
    })
}

/// Whether `from` references one of `targets`, directly or not.
fn reaches(from: &PathBuf, targets: &FxHashSet<PathBuf>, infos: &FxHashMap<PathBuf, ProjectInfo>) -> bool {
    let mut seen = FxHashSet::default();
    let mut pending = vec![from];
    while let Some(p) = pending.pop() {
        for r in infos.get(p).into_iter().flat_map(|i| &i.project_references) {
            if targets.contains(r) {
                return true;
            }
            if seen.insert(r) {
                pending.push(r);
            }
        }
    }
    false
}

fn visit(path: &PathBuf, infos: &FxHashMap<PathBuf, ProjectInfo>, visited: &mut FxHashSet<PathBuf>, order: &mut Vec<PathBuf>) {
    let Some(info) = infos.get(path) else { return };
    if visited.insert(path.clone()) {
        info.project_references.iter().for_each(|r| visit(r, infos, visited, order));
        order.push(path.clone());
    }
}

fn parse<'a>(arena: &'a Bump<'a>, info: &ProjectInfo) -> Vec<&'a SourceFile> {
    info.sources.iter().filter_map(|p| Some(arena.alloc(SourceFile::parse(p.clone(), std::fs::read_to_string(p).ok()?, &info.defines)))).collect()
}

fn walk(dir: &Path, wanted: &str) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = ignore::WalkBuilder::new(dir)
        .filter_entry(|e| {
            let name = e.file_name().to_string_lossy().to_ascii_lowercase();
            !(e.file_type().is_some_and(|t| t.is_dir()) && matches!(name.as_str(), "bin" | "obj" | "node_modules"))
        })
        .build()
        .flatten()
        .map(ignore::DirEntry::into_path)
        .filter(|p| extension(p) == wanted)
        .collect();
    out.sort();
    out
}
