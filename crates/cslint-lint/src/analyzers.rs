//! Optional Roslyn analyzer execution through the installed CoreCLR.

use crate::config::Config;
use crate::semantic::bind::Model;
use crate::semantic::world::{Project, file_key};
use crate::syntax::SourceFile;
use crate::workspace::Workspace;
use crate::{Diagnostic, Edit, Fix, REGISTRY, Rule, RuleRef, Safety, Severity};
use cslint_coreclr::{Project as AnalyzerProject, Request};
use rustc_hash::{FxHashMap, FxHashSet};
use std::path::{Path, PathBuf};

/// Runs the Roslyn analyzers enabled by the configuration and returns their
/// diagnostics as ordinary lint findings.
pub fn run<'a>(workspace: &Workspace<'a>, config: &Config, native: &[Diagnostic<'a>], models: &FxHashMap<usize, Model<'a>>) -> Vec<Diagnostic<'a>> {
    let index: FxHashMap<&Path, usize> = workspace.projects.iter().enumerate().filter_map(|(i, p)| p.info.path.as_deref().map(|path| (path, i))).collect();
    let sdk = if config.project_analyzers { cslint_coreclr::sdk_analyzers() } else { Vec::new() };
    let mut projects = Vec::with_capacity(workspace.projects.len());
    for project in &workspace.projects {
        let info = &project.info;
        let dependencies = info.project_references.iter().filter_map(|p| index.get(p.as_path()).copied()).collect();
        let mut analyzers = config.analyzer_paths.clone();
        if config.project_analyzers {
            analyzers.extend(info.analyzers.iter().cloned());
            analyzers.extend(sdk.iter().cloned());
        }
        analyzers.sort();
        analyzers.dedup();
        let mut severities: FxHashMap<String, FxHashMap<String, String>> = FxHashMap::default();
        if !analyzers.is_empty() && workspace.is_selected(project) {
            for file in &project.files {
                if !workspace.includes(file) || file.generated || config.ignores(&file.path) {
                    continue;
                }
                let resolved = config.resolve(&file.path, project);
                let mut map = FxHashMap::default();
                for (i, rule) in REGISTRY.rules.iter().enumerate() {
                    if !matches!(rule.source.as_str(), "netanalyzers" | "codestyle" | "sdk") {
                        continue;
                    }
                    let severity = resolved.severity(i);
                    if severity > Severity::Off {
                        map.insert(rule.id.clone(), severity.text().to_string());
                    }
                }
                for (id, severity) in resolved.custom_severities() {
                    if severity > Severity::Off {
                        map.insert(id.to_string(), severity.text().to_string());
                    }
                }
                severities.insert(file.path.display().to_string(), map);
            }
        }
        projects.push(AnalyzerProject {
            name: info.name.clone(),
            assembly_name: info.assembly_name.clone(),
            language_version: language_version(info.lang_version.0),
            nullable: match (info.nullable.annotations, info.nullable.warnings) {
                (true, true) => "enable".into(),
                (false, true) => "warnings".into(),
                (true, false) => "annotations".into(),
                _ => "disable".into(),
            },
            allow_unsafe: info.allow_unsafe,
            analyze: workspace.is_selected(project),
            fix: config.collect_analyzer_fixes,
            defines: info.defines.iter().cloned().collect(),
            sources: project.files.iter().map(|f| f.path.clone()).collect(),
            references: info.references.clone(),
            dependencies,
            global_usings: info.global_usings.clone(),
            analyzers,
            severities,
        });
    }
    let request = Request { projects };
    let output = match cslint_coreclr::run(&request) {
        Ok(output) => output,
        Err(err) => {
            eprintln!("warning: Roslyn analyzers: {err:#}");
            return Vec::new();
        }
    };
    for warning in &output.warnings {
        eprintln!("warning: Roslyn analyzer: {warning}");
    }

    let mut files: FxHashMap<PathBuf, (&Project<'a>, &SourceFile)> = FxHashMap::default();
    for project in workspace.selected() {
        for file in &project.files {
            if workspace.includes(file) && !file.generated && !config.ignores(&file.path) {
                files.insert(file.path.clone(), (project, *file));
            }
        }
    }
    let mut seen: FxHashSet<(PathBuf, String, u32)> = FxHashSet::default();
    for d in native {
        seen.insert((d.file.path.clone(), d.rule.id.clone(), d.file.line_col(d.range.start).0));
    }
    let mut suppressions: FxHashMap<usize, crate::suppress::Suppressions> = FxHashMap::default();
    let mut resolved: FxHashMap<PathBuf, crate::config::Resolved> = FxHashMap::default();
    let mut extra_rules: FxHashMap<String, RuleRef> = FxHashMap::default();
    let mut out = Vec::new();
    for d in output.diagnostics {
        let path = crate::project::clean_path(PathBuf::from(&d.file));
        let Some(&(project, file)) = files.get(&path) else { continue };
        let start = offset(file, d.line, d.column);
        let end = offset(file, d.end_line, d.end_column).max(start);
        let line = file.line_col(start).0;
        if !seen.insert((file.path.clone(), d.id.clone(), line)) {
            continue;
        }
        let settings = resolved.entry(file.path.clone()).or_insert_with(|| config.resolve(&file.path, project));
        let (rule, severity) = match REGISTRY.index(&d.id) {
            Some(i) => {
                let severity = settings.severity(i);
                if severity == Severity::Off {
                    continue;
                }
                (RuleRef::Known(&REGISTRY.rules[i]), severity)
            }
            None => {
                let severity = settings.custom_severity(&d.id).unwrap_or(match d.severity.as_str() {
                    "error" => Severity::Error,
                    "warning" => Severity::Warning,
                    "info" | "information" => Severity::Suggestion,
                    "hidden" => Severity::Hint,
                    _ => Severity::Warning,
                });
                if severity == Severity::Off {
                    continue;
                }
                let rule = extra_rules
                    .entry(d.id.clone())
                    .or_insert_with(|| {
                        RuleRef::Analyzer(std::sync::Arc::new(Rule {
                            id: d.id.clone(),
                            source: "analyzer".into(),
                            category: "Analyzer".into(),
                            default: severity,
                            fixable: false,
                        }))
                    })
                    .clone();
                (rule, severity)
            }
        };
        let fix = d.fix.and_then(|fix| {
            let edits = fix
                .edits
                .into_iter()
                .map(|edit| {
                    let edit_start = byte_offset(file, edit.start)?;
                    let edit_end = byte_offset(file, edit.end)?;
                    (edit_start <= edit_end).then_some(Edit { range: edit_start..edit_end, text: edit.new_text })
                })
                .collect::<Option<Vec<_>>>()?;
            (!edits.is_empty()).then_some(Fix { safety: Safety::Suggestion, edits })
        });
        let diagnostic = Diagnostic { rule, severity, file, range: start..end, message: d.message, fix };
        let covered = suppressions
            .entry(file_key(file))
            .or_insert_with(|| {
                let mut s = crate::suppress::collect(file);
                if let Some(model) = models.get(&file_key(file)) {
                    s.add_attributes(model);
                }
                s
            })
            .covers(&diagnostic);
        if !covered {
            out.push(diagnostic);
        }
    }
    out
}

/// Converts a UTF-16 offset to a byte offset, rejecting offsets inside a surrogate pair.
fn byte_offset(file: &SourceFile, units: u32) -> Option<u32> {
    if units == 0 {
        return Some(0);
    }
    let mut seen = 0u32;
    for (i, ch) in file.text.char_indices() {
        if seen == units {
            return Some(i as u32);
        }
        seen += ch.len_utf16() as u32;
        if seen > units {
            return None;
        }
    }
    (seen == units).then_some(file.text.len() as u32)
}

fn language_version(version: u16) -> String {
    match version {
        0 => "latest".into(),
        150 => "preview".into(),
        v => format!("{}.{}", v / 10, v % 10),
    }
}

/// Converts a one-based Roslyn line and UTF-16 column to a byte offset.
fn offset(file: &SourceFile, line: u32, column: u32) -> u32 {
    if line == 0 || line > file.line_count() {
        return 0;
    }
    let range = file.line_range(line - 1);
    let mut text = file.slice(range.clone());
    let mut base = range.start;
    if line == 1 {
        if let Some(rest) = text.strip_prefix('\u{feff}') {
            base += (text.len() - rest.len()) as u32;
            text = rest;
        }
    }
    let content = text.trim_end_matches(['\r', '\n']);
    let target = column.saturating_sub(1);
    let mut units = 0u32;
    for (i, ch) in content.char_indices() {
        if units >= target {
            return base + i as u32;
        }
        units += ch.len_utf16() as u32;
    }
    base + content.len() as u32
}
