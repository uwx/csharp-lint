//! `.csharplintrc.json` (JSON with comments), layered over `.editorconfig` severities.
//!
//! Precedence, lowest first: rule defaults, project `NoWarn`, `.DotSettings`, `.editorconfig`, `categories`,
//! `rules`, matching `overrides`, command line.

use super::{REGISTRY, Severity, options};
use crate::semantic::world::Project;
use anyhow::{Context, Result, bail};
use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use rustc_hash::FxHashMap;
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub const FILE_NAMES: [&str; 2] = [".csharplintrc.json", ".csharplintrc.jsonc"];

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Raw {
    #[serde(rename = "$schema")]
    _schema: Option<String>,
    #[serde(default)]
    extends: Vec<String>,
    /// Rule sources to enable; all when absent.
    plugins: Option<Vec<String>>,
    #[serde(default)]
    categories: serde_json::Map<String, serde_json::Value>,
    #[serde(default)]
    rules: serde_json::Map<String, serde_json::Value>,
    #[serde(default)]
    overrides: Vec<RawOverride>,
    #[serde(default)]
    ignore_patterns: Vec<String>,
    #[serde(default)]
    analyzers: Option<RawAnalyzers>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawAnalyzers {
    #[serde(default)]
    enabled: bool,
    #[serde(default)]
    paths: Vec<String>,
    #[serde(default = "yes")]
    project: bool,
}

fn yes() -> bool {
    true
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawOverride {
    files: Vec<String>,
    #[serde(default)]
    exclude_files: Vec<String>,
    #[serde(default)]
    rules: serde_json::Map<String, serde_json::Value>,
}

/// Rule severities and the options given next to them.
type RuleSettings = (Vec<(usize, Severity)>, Vec<(String, String)>, Vec<(String, Severity)>);

struct Override {
    files: GlobSet,
    exclude: GlobSet,
    rules: Vec<(usize, Severity)>,
    options: Vec<(String, String)>,
    custom: Vec<(String, Severity)>,
}

pub struct Config {
    pub path: Option<PathBuf>,
    root: PathBuf,
    plugins: Option<Vec<String>>,
    base: Vec<(usize, Severity)>,
    options: Vec<(String, String)>,
    overrides: Vec<Override>,
    ignore: Option<GlobSet>,
    pub command_line: Vec<(usize, Severity)>,
    /// Problems worth telling the user about.
    pub warnings: Vec<String>,
    editorconfig: Mutex<FxHashMap<PathBuf, Vec<Section>>>,
    /// Run Roslyn analyzers through the installed CoreCLR.
    pub analyzers_enabled: bool,
    /// Extra analyzer assemblies from the configuration.
    pub analyzer_paths: Vec<PathBuf>,
    /// Include analyzers referenced by the project (`Analyzer` items and NuGet assets).
    pub project_analyzers: bool,
    /// Severities for rules that only exist in custom Roslyn analyzers.
    custom_rules: FxHashMap<String, Severity>,
    /// Ask the Roslyn bridge for analyzer code fixes while fixing.
    pub collect_analyzer_fixes: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            path: None,
            root: PathBuf::new(),
            plugins: None,
            base: Vec::new(),
            options: Vec::new(),
            overrides: Vec::new(),
            ignore: None,
            command_line: Vec::new(),
            warnings: Vec::new(),
            editorconfig: Mutex::new(FxHashMap::default()),
            analyzers_enabled: false,
            analyzer_paths: Vec::new(),
            project_analyzers: true,
            custom_rules: FxHashMap::default(),
            collect_analyzer_fixes: false,
        }
    }
}

#[derive(Clone)]
struct Section {
    files: GlobSet,
    rules: Vec<(usize, Severity)>,
    /// Severities attached to style options, lower priority than rule-specific settings.
    style_rules: Vec<(usize, Severity)>,
    /// Style options, lowercase keys, without a `:severity` suffix.
    options: Vec<(String, String)>,
    /// `dotnet_analyzer_diagnostic` severities: a lowercase category, or everything.
    bulk: Vec<(Option<String>, Severity)>,
    /// `dotnet_diagnostic.ID.severity` for ids that are not in the catalog.
    custom: Vec<(String, Severity)>,
}

/// Severities and style options for one file.
pub struct Resolved {
    severities: Vec<Severity>,
    options: FxHashMap<String, String>,
    custom: FxHashMap<String, Severity>,
}

impl Resolved {
    pub fn severity(&self, rule: usize) -> Severity {
        self.severities[rule]
    }
    pub fn custom_severity(&self, id: &str) -> Option<Severity> {
        self.custom.get(&id.to_ascii_lowercase()).copied()
    }
    pub fn custom_severities(&self) -> impl Iterator<Item = (&str, Severity)> {
        self.custom.iter().map(|(id, severity)| (id.as_str(), *severity))
    }
    pub fn option_names(&self) -> impl Iterator<Item = &str> {
        self.options.keys().map(String::as_str)
    }
    pub fn option(&self, key: &str) -> Option<&str> {
        self.options.get(key).map(String::as_str)
    }
}

/// Removes comments and trailing commas outside strings.
fn strip_json(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.trim_start_matches('\u{feff}').chars().peekable();
    let mut in_string = false;
    while let Some(c) = chars.next() {
        if in_string {
            out.push(c);
            if c == '\\' {
                out.extend(chars.next());
            } else if c == '"' {
                in_string = false;
            }
            continue;
        }
        match (c, chars.peek()) {
            ('/', Some('/')) => {
                while chars.peek().is_some_and(|c| *c != '\n') {
                    chars.next();
                }
            }
            ('/', Some('*')) => {
                chars.next();
                let mut previous = ' ';
                for c in chars.by_ref() {
                    if previous == '*' && c == '/' {
                        break;
                    }
                    previous = c;
                }
            }
            (']' | '}', _) => {
                let trimmed = out.trim_end().len();
                if out[..trimmed].ends_with(',') {
                    out.truncate(trimmed - 1);
                }
                out.push(c);
            }
            _ => {
                in_string = c == '"';
                out.push(c);
            }
        }
    }
    out
}

fn globs(patterns: &[String]) -> Result<GlobSet> {
    let mut set = GlobSetBuilder::new();
    for p in patterns {
        // A leading slash anchors the pattern to the configuration directory.
        let anchored = p.starts_with('/');
        let p = p.trim_start_matches("./").trim_start_matches('/').trim_end_matches('/');
        // Unanchored patterns without a directory component match at any depth.
        let p = if anchored || p.contains('/') { p.to_string() } else { format!("**/{p}") };
        for form in [p.clone(), format!("{p}/**")] {
            set.add(GlobBuilder::new(&form).literal_separator(true).case_insensitive(true).build().with_context(|| format!("glob `{p}`"))?);
        }
    }
    Ok(set.build()?)
}

fn severity_of(name: &str, value: &serde_json::Value) -> Result<Severity> {
    let parsed = match value {
        serde_json::Value::String(s) => Severity::parse(s),
        serde_json::Value::Number(n) => match n.as_u64() {
            Some(0) => Some(Severity::Off),
            Some(1) => Some(Severity::Warning),
            Some(2) => Some(Severity::Error),
            _ => None,
        },
        _ => None,
    };
    parsed.with_context(|| format!("`{name}`: expected off, hint, suggestion, warn or error, found {value}"))
}

impl Config {
    /// Finds the closest config at or above `start`.
    pub fn discover(start: &Path) -> Result<Config> {
        let start = start.canonicalize().map(crate::project::clean_path).unwrap_or_else(|_| start.to_path_buf());
        for dir in start.ancestors() {
            for name in FILE_NAMES {
                let path = dir.join(name);
                if path.is_file() {
                    return Config::load(&path);
                }
            }
        }
        Ok(Config { root: start, ..Config::default() })
    }

    pub fn load(path: &Path) -> Result<Config> {
        // Workspace paths are canonical absolute paths, including when `-c` is relative.
        let absolute = path.canonicalize().map(crate::project::clean_path).with_context(|| format!("reading {}", path.display()))?;
        let root = absolute.parent().unwrap_or(Path::new(".")).to_path_buf();
        let mut config = Config { path: Some(path.to_path_buf()), root, ..Config::default() };
        config.merge(path, &mut Vec::new())?;
        Ok(config)
    }

    fn merge(&mut self, path: &Path, seen: &mut Vec<PathBuf>) -> Result<()> {
        // Compare file identities, not the spelling of an extends path: `./a.json`,
        // `sub/../a.json`, and symlinks can all lead back to the same file.
        let identity = path.canonicalize().with_context(|| format!("reading {}", path.display()))?;
        if seen.contains(&identity) {
            bail!("{}: circular `extends`", path.display());
        }
        seen.push(identity);
        let text = std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        let raw: Raw = serde_json::from_str(&strip_json(&text)).with_context(|| format!("parsing {}", path.display()))?;
        for parent in &raw.extends {
            self.merge(&path.parent().unwrap_or(Path::new(".")).join(parent), seen)?;
        }
        if let Some(plugins) = raw.plugins {
            for p in &plugins {
                if !REGISTRY.rules.iter().any(|r| r.source == *p) {
                    bail!("{}: unknown plugin `{p}`", path.display());
                }
            }
            self.plugins = Some(plugins);
        }
        if let Some(analyzers) = raw.analyzers {
            self.analyzers_enabled = analyzers.enabled;
            self.project_analyzers = analyzers.project;
            let base = path.parent().unwrap_or(Path::new("."));
            for p in analyzers.paths {
                let resolved = base.join(&p);
                if resolved.is_file() {
                    self.analyzer_paths.push(resolved);
                } else {
                    self.warnings.push(format!("analyzer path `{p}` does not exist"));
                }
            }
        }
        for (category, value) in &raw.categories {
            let severity = severity_of(category, value)?;
            let before = self.base.len();
            let matching = REGISTRY.rules.iter().enumerate().filter(|(_, r)| r.category.eq_ignore_ascii_case(category));
            self.base.extend(matching.map(|(i, _)| (i, severity)));
            if self.base.len() == before {
                self.warnings.push(format!("unknown category `{category}`"));
            }
        }
        let (rules, options, custom) = self.rules(&raw.rules)?;
        self.base.extend(rules);
        self.options.extend(options);
        self.custom_rules.extend(custom);
        for o in &raw.overrides {
            let (rules, options, custom) = self.rules(&o.rules)?;
            self.overrides.push(Override { files: globs(&o.files)?, exclude: globs(&o.exclude_files)?, rules, options, custom });
        }
        if !raw.ignore_patterns.is_empty() {
            self.ignore = Some(globs(&raw.ignore_patterns)?);
        }
        seen.pop();
        Ok(())
    }

    fn rules(&mut self, map: &serde_json::Map<String, serde_json::Value>) -> Result<RuleSettings> {
        let mut out = Vec::new();
        let mut chosen = Vec::new();
        let mut custom = Vec::new();
        for (name, value) in map {
            let (level, options) = match value {
                serde_json::Value::Array(items) => match items.as_slice() {
                    [level] => (level, None),
                    [level, serde_json::Value::Object(options)] => (level, Some(options)),
                    _ => bail!("`{name}`: expected [severity] or [severity, options object]"),
                },
                level => (level, None),
            };
            let severity = severity_of(name, level)?;
            match REGISTRY.index(name) {
                Some(i) => {
                    if severity > Severity::Off && !REGISTRY.rules[i].implemented() {
                        self.warnings.push(format!("rule `{name}` is not implemented yet and will not report anything"));
                    }
                    out.push((i, severity));
                    for (key, value) in options.into_iter().flatten() {
                        let info = options::of(&REGISTRY.rules[i].id).find(|o| o.key == key).with_context(|| {
                            let known: Vec<&str> = options::of(&REGISTRY.rules[i].id).map(|o| o.key).collect();
                            let hint = if known.is_empty() { "it has no options".to_string() } else { format!("it accepts {}", known.join(", ")) };
                            format!("`{name}`: unknown option `{key}`; {hint}")
                        })?;
                        let text = value.as_str().map_or_else(|| value.to_string(), str::to_ascii_lowercase);
                        if !info.values.is_empty() && !info.values.contains(&text.as_str()) {
                            bail!("`{name}`: `{key}` must be one of {}, found `{text}`", info.values.join(", "));
                        }
                        chosen.push((key.clone(), text));
                    }
                }
                None if self.analyzers_enabled => custom.push((name.to_ascii_lowercase(), severity)),
                None => self.warnings.push(format!("unknown rule `{name}`")),
            }
        }
        Ok((out, chosen, custom))
    }

    pub fn ignores(&self, path: &Path) -> bool {
        self.ignore.as_ref().is_some_and(|g| g.is_match(self.relative(path)))
    }

    fn relative<'a>(&self, path: &'a Path) -> &'a Path {
        path.strip_prefix(&self.root).unwrap_or(path)
    }

    pub fn resolve<'a>(&self, path: &Path, project: &Project<'a>) -> Resolved {
        let mut out: Vec<Severity> = REGISTRY
            .rules
            .iter()
            .map(|r| match &self.plugins {
                Some(p) if !p.contains(&r.source) => Severity::Off,
                _ if project.info.no_warn.contains(&r.id) => Severity::Off,
                _ => r.default,
            })
            .collect();
        for (id, severity) in &project.info.settings.severities {
            if let (Some(rule), Some(severity)) = (REGISTRY.index(id), Severity::parse(severity)) {
                out[rule] = severity;
            }
        }
        let mut apply = |rules: &[(usize, Severity)]| rules.iter().for_each(|(i, s)| out[*i] = *s);
        let mut options = FxHashMap::default();
        let mut custom = FxHashMap::default();
        let sections = self.editorconfig(path);
        // A rule's own severity wins over bulk settings wherever either is written.
        for (category, severity) in sections.iter().flat_map(|s| &s.bulk) {
            let covered = REGISTRY.rules.iter().enumerate().filter(|(_, r)| {
                matches!(r.source.as_str(), "netanalyzers" | "codestyle" | "sdk")
                    && r.default > Severity::Off
                    && category.as_ref().is_none_or(|c| r.category.eq_ignore_ascii_case(c))
            });
            apply(&covered.map(|(i, _)| (i, *severity)).collect::<Vec<_>>());
        }
        for section in &sections {
            apply(&section.style_rules);
        }
        for section in sections {
            apply(&section.rules);
            options.extend(section.options);
            custom.extend(section.custom);
        }
        options.extend(self.options.iter().cloned());
        apply(&self.base);
        custom.extend(self.custom_rules.iter().map(|(id, s)| (id.clone(), *s)));
        let relative = self.relative(path);
        for o in self.overrides.iter().filter(|o| o.files.is_match(relative) && !o.exclude.is_match(relative)) {
            apply(&o.rules);
            options.extend(o.options.iter().cloned());
            custom.extend(o.custom.iter().cloned());
        }
        apply(&self.command_line);
        Resolved { severities: out, options, custom }
    }

    /// Matching `.editorconfig` sections, outermost file first.
    fn editorconfig(&self, path: &Path) -> Vec<Section> {
        let mut chain = Vec::new();
        for dir in path.ancestors().skip(1) {
            let file = dir.join(".editorconfig");
            let mut cache = self.editorconfig.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let sections = cache.entry(file.clone()).or_insert_with(|| std::fs::read_to_string(&file).map(|t| parse_editorconfig(&t)).unwrap_or_default());
            let relative = path.strip_prefix(dir).unwrap_or(path);
            // An empty glob set marks `root = true`.
            let is_root = sections.first().is_some_and(|s| s.files.is_empty());
            chain.push(sections.iter().filter(|s| s.files.is_match(relative)).cloned().collect::<Vec<_>>());
            if is_root {
                break;
            }
        }
        chain.into_iter().rev().flatten().collect()
    }
}

/// `resharper_unused_variable_highlighting` names `UnusedVariable`.
fn resharper_rule(key: &str) -> Option<usize> {
    static NAMES: std::sync::LazyLock<FxHashMap<String, usize>> = std::sync::LazyLock::new(|| {
        let flat = |s: &str| s.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_ascii_lowercase();
        REGISTRY.rules.iter().enumerate().filter(|(_, r)| r.source == "resharper").map(|(i, r)| (flat(&r.id), i)).collect()
    });
    let name = key.strip_prefix("resharper_")?.strip_suffix("_highlighting")?;
    NAMES.get(&name.replace('_', "")).copied()
}

/// ReSharper reads `resharper_csharp_braces_for_for`, `csharp_braces_for_for`, `resharper_braces_for_for` and the bare name.
fn resharper_option(key: &str) -> Option<&'static str> {
    let bare = key.strip_prefix("resharper_").unwrap_or(key);
    let bare = bare.strip_prefix("csharp_").unwrap_or(bare);
    options::find(bare).filter(|o| !o.key.starts_with("dotnet_") && o.key != "file_header_template").map(|o| o.key)
}

fn parse_editorconfig(text: &str) -> Vec<Section> {
    let mut out: Vec<Section> = Vec::new();
    let mut in_section = false;
    for line in text.trim_start_matches('\u{feff}').lines().map(str::trim) {
        if line.is_empty() || line.starts_with(['#', ';']) {
            continue;
        }
        if let Some(pattern) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            in_section = true;
            out.push(Section {
                files: globs(&[pattern.to_string()]).unwrap_or_else(|_| GlobSet::empty()),
                rules: Vec::new(),
                style_rules: Vec::new(),
                options: Vec::new(),
                bulk: Vec::new(),
                custom: Vec::new(),
            });
            continue;
        }
        let Some((key, value)) = line.split_once('=') else { continue };
        let (key, value) = (key.trim().to_ascii_lowercase(), value.trim());
        if !in_section {
            if key == "root" && value.eq_ignore_ascii_case("true") {
                out.insert(
                    0,
                    Section { files: GlobSet::empty(), rules: Vec::new(), style_rules: Vec::new(), options: Vec::new(), bulk: Vec::new(), custom: Vec::new() },
                );
            }
            continue;
        }
        let diagnostic = key.strip_prefix("dotnet_diagnostic.").and_then(|k| k.strip_suffix(".severity"));
        let rule = match diagnostic {
            Some(id) => REGISTRY.index(id),
            None => resharper_rule(&key),
        };
        let Some(section) = out.last_mut() else { continue };
        if let Some(rest) = key.strip_prefix("dotnet_analyzer_diagnostic.") {
            let category = rest.strip_suffix(".severity").and_then(|c| c.strip_prefix("category-")).map(str::to_string);
            if let Some(severity) = Severity::parse(value).filter(|_| category.is_some() || rest == "severity") {
                section.bulk.push((category, severity));
            }
        } else if let (Some(rule), Some(severity)) = (rule, Severity::parse(value)) {
            section.rules.push((rule, severity));
        } else if let (Some(id), Some(severity)) = (diagnostic.filter(|_| rule.is_none()), Severity::parse(value)) {
            section.custom.push((id.to_ascii_lowercase(), severity));
        } else if let Some(name) = resharper_option(&key) {
            section.options.push((name.to_string(), value.split(':').next().unwrap_or(value).trim().to_ascii_lowercase()));
        } else if key == "file_header_template" {
            section.options.push((key, value.to_string()));
        } else if key.starts_with("csharp_") || key.starts_with("dotnet_") {
            // Affixes are case-sensitive and may contain a colon.
            if key.starts_with("dotnet_naming_") {
                section.options.push((key, value.to_string()));
                continue;
            }
            let (value, severity) = value.split_once(':').map_or((value, None), |(v, s)| (v.trim(), Severity::parse(s)));
            if let (Some(info), Some(severity)) = (options::find(&key), severity) {
                section.style_rules.extend(info.rules.iter().filter_map(|id| REGISTRY.index(id)).map(|id| (id, severity)));
            }
            section.options.push((key, value.to_ascii_lowercase()));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_comments_and_trailing_commas_are_accepted() {
        let text = "{ // c\n \"rules\": { \"a//b\": \"off\", /* x */ },\n}";
        let value: serde_json::Value = serde_json::from_str(&strip_json(text)).unwrap();
        assert_eq!(value["rules"]["a//b"], "off");
    }

    #[test]
    fn extends_detects_cycles_without_rejecting_shared_parents() {
        let dir = std::env::temp_dir().join(format!(
            "cslint-config-{}-{}",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        let write = |name: &str, text: &str| std::fs::write(dir.join(name), text).unwrap();
        write("cycle.json", r#"{"extends":["sub/../cycle.json"]}"#);
        let err = match Config::load(&dir.join("cycle.json")) {
            Ok(_) => panic!("cycle must be rejected"),
            Err(err) => err,
        };
        assert!(err.to_string().contains("circular `extends`"), "{err:#}");
        write("base.json", r#"{"rules":{"CA1805":"warn"}}"#);
        write("left.json", r#"{"extends":["base.json"]}"#);
        write("right.json", r#"{"extends":["./base.json"]}"#);
        write("root.json", r#"{"extends":["left.json","right.json"]}"#);
        let config = Config::load(&dir.join("root.json")).unwrap();
        assert_eq!(config.base.iter().filter(|(i, _)| *i == REGISTRY.index("CA1805").unwrap()).count(), 2);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn relative_config_matches_paths_relative_to_its_directory() {
        let name = format!("cslint-config-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos());
        let dir = PathBuf::from(&name);
        std::fs::create_dir(&dir).unwrap();
        let config_path = dir.join("config.json");
        std::fs::write(&config_path, r#"{"ignorePatterns":["generated/**"],"overrides":[{"files":["src/**/*.cs"],"rules":{"CA1805":"warn"}}]}"#).unwrap();
        let config = Config::load(&config_path).unwrap();
        let root = dir.canonicalize().map(crate::project::clean_path).unwrap();
        assert!(config.ignores(&root.join("generated").join("File.cs")));
        assert!(!config.ignores(&root.join("src").join("File.cs")));
        let file = root.join("src").join("nested").join("File.cs");
        assert!(config.overrides[0].files.is_match(config.relative(&file)));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn glob_stars_respect_directory_boundaries() {
        let direct = globs(&["src/*.cs".into()]).unwrap();
        assert!(direct.is_match("src/File.cs"));
        assert!(!direct.is_match("src/nested/File.cs"));

        let recursive = globs(&["src/**/*.cs".into()]).unwrap();
        assert!(recursive.is_match("src/File.cs"));
        assert!(recursive.is_match("src/nested/File.cs"));

        let basename = globs(&["*.cs".into()]).unwrap();
        assert!(basename.is_match("File.cs"));
        assert!(basename.is_match("src/nested/File.cs"));

        let directory = globs(&["generated/".into()]).unwrap();
        assert!(directory.is_match("generated/nested/File.cs"));
        assert!(directory.is_match("src/generated/File.cs"));

        let anchored = globs(&["/File.cs".into(), "/generated/".into()]).unwrap();
        assert!(anchored.is_match("File.cs"));
        assert!(!anchored.is_match("src/File.cs"));
        assert!(anchored.is_match("generated/File.cs"));
        assert!(!anchored.is_match("src/generated/File.cs"));

        let sections = parse_editorconfig("[/File.cs]\ndotnet_diagnostic.CA1805.severity = warning\n");
        assert!(sections[0].files.is_match("File.cs"));
        assert!(!sections[0].files.is_match("src/File.cs"));
    }

    #[test]
    fn editorconfig_maps_both_naming_schemes() {
        let sections = parse_editorconfig("root = true\n[*.cs]\ndotnet_diagnostic.CS0168.severity = none\nresharper_unused_variable_highlighting = error\n");
        assert!(sections[0].files.is_empty());
        let expected = [("CS0168", Severity::Off), ("UnusedVariable", Severity::Error)];
        assert_eq!(sections[1].rules, expected.map(|(id, s)| (REGISTRY.index(id).unwrap(), s)));
        assert!(sections[1].files.is_match("deep/er/A.cs"));
    }

    #[test]
    fn rule_options_are_checked() {
        let parse = |text: &str| Config::default().rules(serde_json::from_str::<serde_json::Value>(text).unwrap().as_object().unwrap());
        let (rules, options, _) = parse(r#"{ "IDE0011": ["warn", { "csharp_prefer_braces": "when_multiline" }] }"#).unwrap();
        assert_eq!(rules, [(REGISTRY.index("IDE0011").unwrap(), Severity::Warning)]);
        assert_eq!(options, [("csharp_prefer_braces".to_string(), "when_multiline".to_string())]);
        assert!(parse(r#"{ "IDE0011": ["warn", { "csharp_prefer_braces": "sometimes" }] }"#).is_err());
        assert!(parse(r#"{ "IDE0011": ["warn", { "csharp_prefer_brackets": true }] }"#).is_err());
        assert!(parse(r#"{ "IDE0011": [] }"#).is_err());
        assert!(parse(r#"{ "IDE0011": ["warn", false] }"#).is_err());
        assert!(parse(r#"{ "IDE0011": ["warn", {}, "ignored"] }"#).is_err());
        assert!(parse(r#"{ "IDE0011": ["warn"] }"#).is_ok());
    }

    #[test]
    fn style_option_severity_is_separate_from_explicit_rule_severity() {
        let sections = parse_editorconfig("[*.cs]\ncsharp_prefer_braces = when_multiline:warning\ndotnet_diagnostic.IDE0011.severity = error\n");
        let rule = REGISTRY.index("IDE0011").unwrap();
        assert_eq!(sections[0].options, [("csharp_prefer_braces".to_string(), "when_multiline".to_string())]);
        assert_eq!(sections[0].style_rules, [(rule, Severity::Warning)]);
        assert_eq!(sections[0].rules, [(rule, Severity::Error)]);
    }

    #[test]
    fn bulk_severities_are_read_per_category() {
        let sections = parse_editorconfig("[*.cs]\ndotnet_analyzer_diagnostic.category-Style.severity = warning\ndotnet_analyzer_diagnostic.severity = none\n");
        assert_eq!(sections[0].bulk, [(Some("style".to_string()), Severity::Warning), (None, Severity::Off)]);
    }

    #[test]
    fn analyzers_configuration_is_optional_and_checked() {
        let dir = std::env::temp_dir().join(format!(
            "cslint-analyzers-{}-{}",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let analyzer = dir.join("a.dll");
        std::fs::write(&analyzer, b"x").unwrap();
        let path = dir.join("c.json");
        std::fs::write(&path, r#"{"analyzers":{"enabled":true,"paths":["a.dll","missing.dll"]}}"#).unwrap();
        let config = Config::load(&path).unwrap();
        assert!(config.analyzers_enabled);
        assert!(config.project_analyzers);
        assert_eq!(config.analyzer_paths, vec![analyzer]);
        assert_eq!(config.warnings.len(), 1);
        let off = dir.join("off.json");
        std::fs::write(&off, r#"{"analyzers":{"enabled":false,"project":false}}"#).unwrap();
        let config = Config::load(&off).unwrap();
        assert!(!config.analyzers_enabled);
        assert!(!config.project_analyzers);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn custom_analyzer_rules_accept_severities() {
        let dir = std::env::temp_dir().join(format!(
            "cslint-custom-rules-{}-{}",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("c.json");
        std::fs::write(&path, r#"{"analyzers":{"enabled":true},"rules":{"CUSTOM001":"error"}}"#).unwrap();
        let config = Config::load(&path).unwrap();
        assert!(config.warnings.is_empty());
        assert_eq!(config.custom_rules.get("custom001"), Some(&Severity::Error));
        let sections = parse_editorconfig("[*.cs]\ndotnet_diagnostic.CUSTOM001.severity = warning\n");
        assert_eq!(sections[0].custom, [("custom001".to_string(), Severity::Warning)]);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn options_name_known_rules() {
        for o in options::OPTIONS {
            assert!(o.rules.iter().all(|r| REGISTRY.get(r).is_some_and(|r| r.implemented())), "{}", o.key);
        }
    }
}
