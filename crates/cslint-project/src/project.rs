//! Finds projects and evaluates enough MSBuild to know their sources, options and references.
//! NuGet assets come from `obj/project.assets.json`; framework references from the installed packs.

use anyhow::{Context, Result};
use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use quick_xml::events::Event;
use rustc_hash::{FxHashMap, FxHashSet};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct LangVersion(pub u16);

impl LangVersion {
    pub const LATEST: LangVersion = LangVersion(150);
    fn parse(text: &str, default: LangVersion) -> LangVersion {
        match text.trim().to_ascii_lowercase().as_str() {
            "" | "default" => default,
            "latest" | "latestmajor" | "preview" => Self::LATEST,
            v => {
                let mut parts = v.split('.').map(|p| p.parse::<u16>().unwrap_or(0));
                LangVersion(parts.next().unwrap_or(0) * 10 + parts.next().unwrap_or(0))
            }
        }
    }
    /// `at_least(12)` for C# 12.
    pub fn at_least(self, major: u16) -> bool {
        self.0 >= major * 10
    }
}

/// Everything the analysis needs to know about one project.
#[derive(Clone, Debug)]
pub struct ProjectInfo {
    pub path: Option<PathBuf>,
    pub dir: PathBuf,
    pub name: String,
    pub assembly_name: String,
    pub root_namespace: String,
    pub target_framework: String,
    pub lang_version: LangVersion,
    pub nullable: Nullable,
    pub is_executable: bool,
    pub allow_unsafe: bool,
    pub documentation: bool,
    pub defines: FxHashSet<String>,
    pub no_warn: FxHashSet<String>,
    /// Every word in Razor files, which may use any member they name.
    pub markup_words: FxHashSet<String>,
    pub settings: crate::dotsettings::DotSettings,
    pub global_usings: Vec<String>,
    pub sources: Vec<PathBuf>,
    /// Files named more than once in the compile items.
    pub duplicate_sources: Vec<PathBuf>,
    pub references: Vec<PathBuf>,
    /// References whose `EmbedInteropTypes` metadata is true.
    pub embed_interop_references: FxHashSet<PathBuf>,
    /// References with a non-global alias, which are not in the global alias.
    pub aliased_references: FxHashSet<PathBuf>,
    /// Added net modules (`AddModules`).
    pub add_modules: Vec<PathBuf>,
    /// Roslyn analyzers: explicit `Analyzer` items and NuGet analyzer assets.
    pub analyzers: Vec<PathBuf>,
    pub project_references: Vec<PathBuf>,
    pub friends: Vec<String>,
    pub properties: FxHashMap<String, String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Nullable {
    pub annotations: bool,
    pub warnings: bool,
}

impl Nullable {
    pub fn parse(text: &str) -> Nullable {
        match text.trim().to_ascii_lowercase().as_str() {
            "enable" => Nullable { annotations: true, warnings: true },
            "annotations" => Nullable { annotations: true, warnings: false },
            "warnings" => Nullable { annotations: false, warnings: true },
            _ => Nullable::default(),
        }
    }
}

// ---- XML ----

#[derive(Debug, Default)]
struct Element {
    name: String,
    attributes: Vec<(String, String)>,
    children: Vec<Element>,
    text: String,
}

impl Element {
    fn attr(&self, name: &str) -> Option<&str> {
        self.attributes.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }
}

fn parse_xml(path: &Path) -> Result<Element> {
    let text = std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let mut reader = quick_xml::Reader::from_str(text.trim_start_matches('\u{feff}'));
    let mut stack = vec![Element::default()];
    let element = |e: &quick_xml::events::BytesStart| Element {
        name: String::from_utf8_lossy(e.local_name().as_ref()).into_owned(),
        attributes: e
            .attributes()
            .flatten()
            .map(|a| (String::from_utf8_lossy(a.key.local_name().as_ref()).into_owned(), a.unescape_value().map(|v| v.into_owned()).unwrap_or_default()))
            .collect(),
        ..Element::default()
    };
    loop {
        match reader.read_event().with_context(|| format!("parsing {}", path.display()))? {
            Event::Start(e) => stack.push(element(&e)),
            Event::Empty(e) => {
                let e = element(&e);
                if let Some(top) = stack.last_mut() {
                    top.children.push(e);
                }
            }
            Event::End(_) => {
                if let Some(done) = stack.pop() {
                    match stack.last_mut() {
                        Some(top) => top.children.push(done),
                        None => return Ok(done),
                    }
                }
            }
            Event::Text(t) => {
                if let Some(top) = stack.last_mut() {
                    top.text.push_str(&t.decode().unwrap_or_default());
                }
            }
            Event::GeneralRef(r) => {
                if let Some(top) = stack.last_mut() {
                    let entity: &[u8] = &r;
                    match entity {
                        b"amp" => top.text.push('&'),
                        b"lt" => top.text.push('<'),
                        b"gt" => top.text.push('>'),
                        b"quot" => top.text.push('"'),
                        b"apos" => top.text.push('\''),
                        _ => {}
                    }
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    let root = stack.into_iter().next().unwrap_or_default();
    root.children.into_iter().next().context("empty project file")
}

// ---- MSBuild ----

#[derive(Default)]
struct Evaluation {
    properties: FxHashMap<String, String>,
    /// `(item type, include/remove/update, spec, element metadata)` in document order.
    items: Vec<Item>,
    package_versions: FxHashMap<String, String>,
    imported: FxHashSet<PathBuf>,
}

struct Item {
    kind: String,
    remove: bool,
    spec: String,
    dir: PathBuf,
    metadata: Vec<(String, String)>,
}

impl Evaluation {
    fn get(&self, name: &str) -> &str {
        self.properties.get(&name.to_ascii_lowercase()).map_or("", String::as_str)
    }
    fn set(&mut self, name: &str, value: impl Into<String>) {
        self.properties.insert(name.to_ascii_lowercase(), value.into());
    }
    fn is_true(&self, name: &str) -> bool {
        matches!(self.get(name).to_ascii_lowercase().as_str(), "true" | "enable" | "yes" | "on")
    }

    /// Expands `$(Property)`; property functions evaluate to their raw text or empty.
    fn expand(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(start) = rest.find("$(") {
            out.push_str(&rest[..start]);
            let body = &rest[start + 2..];
            let mut depth = 1;
            let end = body
                .char_indices()
                .find(|(_, c)| {
                    match c {
                        '(' => depth += 1,
                        ')' => depth -= 1,
                        _ => {}
                    }
                    depth == 0
                })
                .map_or(body.len(), |(i, _)| i);
            out.push_str(&self.property_function(&body[..end]));
            rest = body.get(end + 1..).unwrap_or("");
        }
        out.push_str(rest);
        out
    }

    fn property_function(&self, body: &str) -> String {
        if let Some(args) = body.strip_prefix("[MSBuild]::") {
            let (name, args) = args.split_once('(').unwrap_or((args, ""));
            let args: Vec<String> = args.trim_end_matches(')').split(',').map(|a| self.expand(a.trim().trim_matches('\''))).collect();
            let arg = |i: usize| args.get(i).map_or("", String::as_str);
            return match name {
                "GetPathOfFileAbove" => find_above(Path::new(arg(1)), arg(0)).map_or(String::new(), |p| p.display().to_string()),
                "GetDirectoryNameOfFileAbove" => {
                    find_above(Path::new(arg(0)), arg(1)).and_then(|p| p.parent().map(|d| d.display().to_string())).unwrap_or_default()
                }
                "GetTargetFrameworkIdentifier" => framework_identifier(arg(0)).to_string(),
                "IsTargetFrameworkCompatible" => framework_compatible(arg(0), arg(1)).to_string(),
                "IsOSPlatform" => arg(0).eq_ignore_ascii_case(std::env::consts::OS).to_string(),
                "EnsureTrailingSlash" | "NormalizeDirectory" => format!("{}/", arg(0).trim_end_matches(['/', '\\'])),
                "NormalizePath" => args.join("/"),
                "ValueOrDefault" => if arg(0).is_empty() { arg(1) } else { arg(0) }.to_string(),
                "VersionGreaterThanOrEquals" => (version_key(arg(0)) >= version_key(arg(1))).to_string(),
                "VersionLessThan" => (version_key(arg(0)) < version_key(arg(1))).to_string(),
                _ => String::new(),
            };
        }
        if body.starts_with('[') {
            return String::new();
        }
        let Some((name, call)) = body.split_once('.') else { return self.get(body).to_string() };
        let value = self.get(name).to_string();
        let argument = call.split_once('(').map_or("", |(_, a)| a.trim_end_matches(')'));
        let argument = self.expand(argument.trim_matches(['\'', '"', '`']));
        match call.split('(').next().unwrap_or("") {
            "Contains" => value.contains(&argument).to_string(),
            "StartsWith" => value.starts_with(&argument).to_string(),
            "EndsWith" => value.ends_with(&argument).to_string(),
            "ToLower" | "ToLowerInvariant" => value.to_lowercase(),
            "ToUpper" | "ToUpperInvariant" => value.to_uppercase(),
            "Trim" => value.trim().to_string(),
            "TrimEnd" => value.trim_end_matches(argument.as_str()).to_string(),
            _ => value,
        }
    }

    fn condition(&self, element: &Element, dir: &Path) -> bool {
        element.attr("Condition").is_none_or(|c| Condition { text: c, evaluation: self, dir }.or())
    }

    fn import(&mut self, path: &Path) {
        let Ok(path) = path.canonicalize().map(clean_path) else { return };
        if !self.imported.insert(path.clone()) {
            return;
        }
        let Ok(root) = parse_xml(&path) else { return };
        let saved: Vec<(&str, String)> =
            ["MSBuildThisFileDirectory", "MSBuildThisFile", "MSBuildThisFileFullPath"].map(|n| (n, self.get(n).to_string())).into();
        let dir = path.parent().map(Path::to_path_buf).unwrap_or_default();
        self.set("MSBuildThisFileDirectory", format!("{}/", dir.display()));
        self.set("MSBuildThisFile", path.file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned()));
        self.set("MSBuildThisFileFullPath", path.display().to_string());
        self.evaluate(&root, &dir);
        for (name, value) in saved {
            self.set(name, value);
        }
    }

    fn evaluate(&mut self, parent: &Element, dir: &Path) {
        for element in &parent.children {
            if !self.condition(element, dir) {
                continue;
            }
            match element.name.as_str() {
                "PropertyGroup" => {
                    for p in &element.children {
                        if self.condition(p, dir) {
                            let value = self.expand(p.text.trim());
                            self.set(&p.name, value);
                        }
                    }
                }
                "ItemGroup" => {
                    for i in &element.children {
                        if self.condition(i, dir) {
                            self.item(i, dir);
                        }
                    }
                }
                "Import" => {
                    if let Some(project) = element.attr("Project").filter(|_| element.attr("Sdk").is_none()) {
                        let path = self.expand(project).replace('\\', "/");
                        self.import(&dir.join(path));
                    }
                }
                "ImportGroup" => self.evaluate(element, dir),
                "Choose" => {
                    let branch = element.children.iter().find(|c| c.name == "Otherwise" || self.condition(c, dir));
                    if let Some(branch) = branch {
                        self.evaluate(branch, dir);
                    }
                }
                _ => {}
            }
        }
    }

    fn item(&mut self, element: &Element, dir: &Path) {
        let mut metadata: Vec<(String, String)> = element.attributes.clone();
        metadata.extend(element.children.iter().map(|c| (c.name.clone(), c.text.trim().to_string())));
        if element.name == "PackageVersion" {
            if let (Some(id), Some(v)) = (element.attr("Include"), element.attr("Version")) {
                let version = self.expand(v);
                self.package_versions.insert(id.to_ascii_lowercase(), version);
            }
            return;
        }
        for (attribute, remove) in [("Include", false), ("Remove", true)] {
            let Some(spec) = element.attr(attribute) else { continue };
            for spec in self.expand(spec).split(';').map(str::trim).filter(|s| !s.is_empty()) {
                self.items.push(Item {
                    kind: element.name.clone(),
                    remove,
                    spec: spec.to_string(),
                    dir: dir.to_path_buf(),
                    metadata: metadata.iter().map(|(k, v)| (k.clone(), self.expand(v))).collect(),
                });
            }
        }
    }

    fn items(&self, kind: &str) -> impl Iterator<Item = &Item> {
        self.items.iter().filter(move |i| i.kind.eq_ignore_ascii_case(kind))
    }
}

struct Condition<'a> {
    text: &'a str,
    evaluation: &'a Evaluation,
    dir: &'a Path,
}

impl Condition<'_> {
    fn eat(&mut self, token: &str) -> bool {
        self.text = self.text.trim_start();
        if self.text.len() >= token.len() && self.text.is_char_boundary(token.len()) && self.text[..token.len()].eq_ignore_ascii_case(token) {
            self.text = &self.text[token.len()..];
            return true;
        }
        false
    }
    fn or(&mut self) -> bool {
        let mut value = self.and();
        while self.eat("or ")
            || self.eat("or(") && {
                self.text = self.text.trim_start();
                true
            }
        {
            value |= self.and();
        }
        value
    }
    fn and(&mut self) -> bool {
        let mut value = self.comparison();
        while self.eat("and ") {
            value &= self.comparison();
        }
        value
    }
    fn comparison(&mut self) -> bool {
        if self.eat("!") && !self.text.starts_with('=') {
            return !self.comparison();
        }
        if self.eat("(") {
            let value = self.or();
            self.eat(")");
            return value;
        }
        if self.eat("Exists") || self.eat("HasTrailingSlash") {
            self.eat("(");
            let path = self.operand();
            self.eat(")");
            return !path.is_empty() && self.dir.join(path.replace('\\', "/")).exists();
        }
        let left = self.operand();
        let number = |s: &str| version_key(s);
        for (token, test) in [("==", (|l: &str, r: &str| l.eq_ignore_ascii_case(r)) as fn(&str, &str) -> bool), ("!=", |l, r| !l.eq_ignore_ascii_case(r))] {
            if self.eat(token) {
                let right = self.operand();
                return test(left.trim(), right.trim());
            }
        }
        for (token, test) in [
            (">=", (|o| o != std::cmp::Ordering::Less) as fn(std::cmp::Ordering) -> bool),
            ("<=", |o| o != std::cmp::Ordering::Greater),
            (">", |o| o == std::cmp::Ordering::Greater),
            ("<", |o| o == std::cmp::Ordering::Less),
        ] {
            if self.eat(token) {
                let right = self.operand();
                return test(number(&left).cmp(&number(&right)));
            }
        }
        left.eq_ignore_ascii_case("true")
    }
    fn operand(&mut self) -> String {
        self.text = self.text.trim_start();
        if let Some(rest) = self.text.strip_prefix('\'') {
            let mut depth = 0;
            let end = rest
                .char_indices()
                .find(|(_, c)| {
                    match c {
                        '(' => depth += 1,
                        ')' => depth -= 1,
                        _ => {}
                    }
                    *c == '\'' && depth <= 0
                })
                .map_or(rest.len(), |(i, _)| i);
            self.text = rest.get(end + 1..).unwrap_or("");
            return self.evaluation.expand(&rest[..end]);
        }
        let mut depth = 0;
        let end = self
            .text
            .char_indices()
            .find(|(_, c)| {
                match c {
                    '(' => depth += 1,
                    ')' => depth -= 1,
                    _ => {}
                }
                depth < 0 || depth == 0 && matches!(c, ' ' | '=' | '!' | '<' | '>')
            })
            .map_or(self.text.len(), |(i, _)| i);
        let (operand, rest) = self.text.split_at(end);
        self.text = rest;
        self.evaluation.expand(operand)
    }
}

fn version_key(text: &str) -> Vec<u32> {
    let digits = text.trim().trim_start_matches(['v', 'V']);
    let core = digits.split(['-', '+']).next().unwrap_or("");
    let mut key: Vec<u32> = core.split('.').map(|p| p.parse().unwrap_or(0)).collect();
    while key.last() == Some(&0) {
        key.pop();
    }
    key
}

fn find_above(start: &Path, name: &str) -> Option<PathBuf> {
    start.ancestors().map(|d| d.join(name)).find(|p| p.is_file())
}

fn framework_identifier(tfm: &str) -> &'static str {
    if tfm.starts_with("netstandard") {
        ".NETStandard"
    } else if tfm.starts_with("netcoreapp") || tfm.contains('.') {
        ".NETCoreApp"
    } else {
        ".NETFramework"
    }
}

/// Numeric version of a TFM: `net8.0-windows` is 8.0, `net472` is 4.72.
pub fn framework_version(tfm: &str) -> Vec<u32> {
    let base = tfm.split('-').next().unwrap_or(tfm);
    let digits = base.trim_start_matches(|c: char| !c.is_ascii_digit());
    if base.contains('.') { version_key(digits) } else { digits.chars().filter_map(|c| c.to_digit(10)).collect() }
}

fn framework_compatible(target: &str, candidate: &str) -> bool {
    framework_identifier(target) == framework_identifier(candidate) && framework_version(target) >= framework_version(candidate)
}

/// Removes the `\\?\` prefix `canonicalize` adds on Windows.
pub fn clean_path(path: PathBuf) -> PathBuf {
    match path.to_str().and_then(|s| s.strip_prefix(r"\\?\")) {
        Some(s) if !s.starts_with("UNC") => PathBuf::from(s),
        _ => path,
    }
}

fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::CurDir => {}
            p => out.push(p),
        }
    }
    out
}

// ---- discovery ----

/// Projects listed in a `.sln` or `.slnx`.
pub fn solution_projects(path: &Path) -> Result<Vec<PathBuf>> {
    let dir = path.parent().unwrap_or(Path::new("."));
    let mut out = Vec::new();
    if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("slnx")) {
        fn collect(e: &Element, out: &mut Vec<String>) {
            if e.name == "Project" {
                out.extend(e.attr("Path").map(str::to_string));
            }
            e.children.iter().for_each(|c| collect(c, out));
        }
        let mut paths = Vec::new();
        collect(&parse_xml(path)?, &mut paths);
        out.extend(paths);
    } else {
        let text = std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        for line in text.lines().filter(|l| l.trim_start().starts_with("Project(")) {
            out.extend(line.split('"').nth(5).map(str::to_string));
        }
    }
    Ok(out
        .into_iter()
        .filter(|p| p.to_ascii_lowercase().ends_with(".csproj"))
        .map(|p| normalize(&dir.join(p.replace('\\', "/"))))
        .filter(|p| p.is_file())
        .collect())
}

fn dotnet_roots() -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = std::env::var_os("DOTNET_ROOT").map(PathBuf::from).into_iter().collect();
    if cfg!(windows) {
        roots.extend(std::env::var_os("ProgramFiles").map(|p| PathBuf::from(p).join("dotnet")));
    }
    roots.extend(["/usr/share/dotnet", "/usr/lib/dotnet", "/usr/local/share/dotnet", "/usr/lib64/dotnet"].map(PathBuf::from));
    roots.extend(home().map(|h| h.join(".dotnet")));
    roots.retain(|r| r.join("packs").is_dir());
    roots
}

fn home() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from)
}

fn nuget_root() -> Option<PathBuf> {
    std::env::var_os("NUGET_PACKAGES").map(PathBuf::from).or_else(|| home().map(|h| h.join(".nuget/packages")))
}

fn dlls(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("dll")))
        .collect();
    out.sort();
    out
}

/// Reference assemblies of a targeting pack such as `Microsoft.NETCore.App.Ref`.
fn targeting_pack(pack: &str, tfm: &str) -> Vec<PathBuf> {
    let version = framework_version(tfm);
    let major = version.first().copied().unwrap_or(0);
    let mut candidates: Vec<(Vec<u32>, bool, PathBuf)> = Vec::new();
    let mut parents: Vec<PathBuf> = dotnet_roots().into_iter().map(|r| r.join("packs").join(pack)).collect();
    parents.extend(nuget_root().map(|n| n.join(pack.to_ascii_lowercase())));
    for entry in parents.iter().filter_map(|p| std::fs::read_dir(p).ok()).flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        candidates.push((version_key(&name), !name.contains('-'), entry.path()));
    }
    let same: Vec<_> = candidates.iter().filter(|c| c.0.first() == Some(&major)).cloned().collect();
    let mut pool = if same.is_empty() { candidates } else { same };
    pool.sort();
    // The newest matching pack; a missing major falls back to the newest one installed.
    pool.last().and_then(|(_, _, dir)| std::fs::read_dir(dir.join("ref")).ok()?.flatten().map(|e| e.path()).max()).map(|d| dlls(&d)).unwrap_or_default()
}

pub fn framework_references(tfm: &str, frameworks: &[&str]) -> Vec<PathBuf> {
    match framework_identifier(tfm) {
        ".NETStandard" => {
            let nuget = nuget_root().unwrap_or_default();
            if framework_version(tfm) >= vec![2, 1] {
                let found = targeting_pack("NETStandard.Library.Ref", tfm);
                if !found.is_empty() {
                    return found;
                }
            }
            let found = dlls(&nuget.join("netstandard.library/2.0.3/build/netstandard2.0/ref"));
            if found.is_empty() { targeting_pack("NETStandard.Library.Ref", tfm) } else { found }
        }
        ".NETFramework" => {
            let digits: String = tfm.chars().filter(char::is_ascii_digit).collect();
            let version = digits.chars().map(String::from).collect::<Vec<_>>().join(".");
            let nuget = nuget_root().unwrap_or_default();
            let mut dirs = Vec::new();
            for package in std::fs::read_dir(nuget.join(format!("microsoft.netframework.referenceassemblies.net{digits}"))).into_iter().flatten().flatten() {
                dirs.push(package.path().join(format!("build/.NETFramework/v{version}")));
            }
            if let Some(p) = std::env::var_os("ProgramFiles(x86)") {
                dirs.push(PathBuf::from(p).join(format!("Reference Assemblies/Microsoft/Framework/.NETFramework/v{version}")));
            }
            dirs.into_iter()
                .map(|d| {
                    let mut all = dlls(&d);
                    all.extend(dlls(&d.join("Facades")));
                    all
                })
                .find(|d| !d.is_empty())
                .unwrap_or_default()
        }
        _ => frameworks.iter().flat_map(|f| targeting_pack(&format!("{f}.Ref"), tfm)).collect(),
    }
}

/// Newest .NET with installed reference assemblies, for files without a project.
pub fn newest_framework() -> String {
    let mut best = 0;
    for root in dotnet_roots() {
        for entry in std::fs::read_dir(root.join("packs/Microsoft.NETCore.App.Ref")).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.contains('-') {
                best = best.max(version_key(&name).first().copied().unwrap_or(0));
            }
        }
    }
    format!("net{}.0", if best == 0 { 10 } else { best })
}

fn default_lang_version(tfm: &str) -> LangVersion {
    let version = framework_version(tfm);
    match (framework_identifier(tfm), version.first().copied().unwrap_or(0)) {
        (".NETCoreApp", major) if major >= 5 => LangVersion((major as u16 + 4) * 10),
        (".NETCoreApp", 3) => LangVersion(80),
        (".NETStandard", _) if version >= vec![2, 1] => LangVersion(80),
        _ => LangVersion(73),
    }
}

fn framework_defines(tfm: &str, defines: &mut FxHashSet<String>) {
    let version = framework_version(tfm);
    let major = version.first().copied().unwrap_or(0);
    let mut add = |s: String| {
        defines.insert(s);
    };
    match framework_identifier(tfm) {
        ".NETCoreApp" => {
            add("NETCOREAPP".into());
            if major >= 5 {
                add("NET".into());
                add(format!("NET{major}_0"));
                (5..=major).for_each(|m| add(format!("NET{m}_0_OR_GREATER")));
            } else {
                let minor = version.get(1).copied().unwrap_or(0);
                add(format!("NETCOREAPP{major}_{minor}"));
            }
            for (m, n) in [(1, 0), (1, 1), (2, 0), (2, 1), (2, 2), (3, 0), (3, 1)] {
                if version >= vec![m, n] || major >= 5 {
                    add(format!("NETCOREAPP{m}_{n}_OR_GREATER"));
                }
            }
        }
        ".NETStandard" => {
            add("NETSTANDARD".into());
            let minor = version.get(1).copied().unwrap_or(0);
            add(format!("NETSTANDARD{major}_{minor}"));
            for (m, n) in [(1, 0), (1, 1), (1, 2), (1, 3), (1, 4), (1, 5), (1, 6), (2, 0), (2, 1)] {
                if (m, n) <= (major, minor) {
                    add(format!("NETSTANDARD{m}_{n}_OR_GREATER"));
                }
            }
        }
        _ => {
            let digits: String = version.iter().map(ToString::to_string).collect();
            add("NETFRAMEWORK".into());
            add(format!("NET{digits}"));
            for v in ["20", "35", "40", "45", "451", "452", "46", "461", "462", "47", "471", "472", "48", "481"] {
                if framework_version(&format!("net{v}")) <= version {
                    add(format!("NET{v}_OR_GREATER"));
                }
            }
        }
    }
}

const IMPLICIT_USINGS: [&str; 7] =
    ["System", "System.Collections.Generic", "System.IO", "System.Linq", "System.Net.Http", "System.Threading", "System.Threading.Tasks"];
const WEB_USINGS: [&str; 9] = [
    "System.Net.Http.Json",
    "Microsoft.AspNetCore.Builder",
    "Microsoft.AspNetCore.Hosting",
    "Microsoft.AspNetCore.Http",
    "Microsoft.AspNetCore.Routing",
    "Microsoft.Extensions.Configuration",
    "Microsoft.Extensions.DependencyInjection",
    "Microsoft.Extensions.Hosting",
    "Microsoft.Extensions.Logging",
];

fn glob_set(patterns: impl Iterator<Item = String>) -> GlobSet {
    let mut set = GlobSetBuilder::new();
    for p in patterns {
        if let Ok(g) = GlobBuilder::new(&p).case_insensitive(true).literal_separator(true).build() {
            set.add(g);
        }
    }
    set.build().unwrap_or_else(|_| GlobSet::empty())
}

/// Evaluates a project for its first (or preferred) target framework.
pub fn load(path: &Path, framework: Option<&str>) -> Result<ProjectInfo> {
    let path = clean_path(path.canonicalize().with_context(|| format!("{}", path.display()))?);
    let dir = path.parent().map(Path::to_path_buf).unwrap_or_default();
    let root = parse_xml(&path)?;
    let name = path.file_stem().map_or(String::new(), |s| s.to_string_lossy().into_owned());
    let sdk = root.attr("Sdk").unwrap_or("").to_string();

    let mut tfm = framework.unwrap_or("").to_string();
    let mut evaluation = Evaluation::default();
    // Properties like TargetFrameworks are needed before conditions on TargetFramework make sense.
    for pass in 0..2 {
        evaluation = Evaluation::default();
        for (k, v) in
            [("Configuration", "Debug"), ("Platform", "AnyCPU"), ("OS", if cfg!(windows) { "Windows_NT" } else { "Unix" }), ("DefineConstants", "DEBUG;TRACE")]
        {
            evaluation.set(k, v);
        }
        evaluation.set("MSBuildProjectName", name.clone());
        evaluation.set("MSBuildProjectDirectory", dir.display().to_string());
        evaluation.set("MSBuildProjectFullPath", path.display().to_string());
        evaluation.set("MSBuildProjectFile", format!("{name}.csproj"));
        if pass == 1 && !tfm.is_empty() {
            evaluation.set("TargetFramework", tfm.clone());
        }
        if let Some(props) = find_above(&dir, "Directory.Build.props") {
            evaluation.import(&props);
        }
        if let Some(props) = find_above(&dir, "Directory.Packages.props") {
            evaluation.import(&props);
        }
        evaluation.set("MSBuildThisFileDirectory", format!("{}/", dir.display()));
        evaluation.evaluate(&root, &dir);
        if let Some(targets) = find_above(&dir, "Directory.Build.targets") {
            evaluation.import(&targets);
        }
        if tfm.is_empty() {
            let list = evaluation.get("TargetFrameworks");
            let list = if list.is_empty() { evaluation.get("TargetFramework") } else { list };
            tfm = list
                .split(';')
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .max_by_key(|t| {
                    let rank = match framework_identifier(t) {
                        ".NETCoreApp" => 2,
                        ".NETStandard" => 1,
                        _ => 0,
                    };
                    (rank, framework_version(t), std::cmp::Reverse(t.len()))
                })
                .unwrap_or("")
                .to_string();
            if tfm.is_empty() {
                let legacy = evaluation.get("TargetFrameworkVersion").trim_start_matches('v').replace('.', "");
                tfm = if legacy.is_empty() { newest_framework() } else { format!("net{legacy}") };
            }
        }
    }

    let web = sdk.contains(".Web") || sdk.contains("Razor") && sdk.contains("Web");
    let mut frameworks = vec!["Microsoft.NETCore.App"];
    let mut framework_items: Vec<String> = evaluation.items("FrameworkReference").map(|i| i.spec.clone()).collect();
    if web {
        framework_items.push("Microsoft.AspNetCore.App".into());
    }
    if evaluation.is_true("UseWPF") || evaluation.is_true("UseWindowsForms") {
        framework_items.push("Microsoft.WindowsDesktop.App".into());
    }
    let assets = std::fs::read_to_string(dir.join("obj/project.assets.json")).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok());
    if let Some(assets) = &assets {
        if let Some(refs) = assets["project"]["frameworks"].as_object().and_then(|f| f.values().next()) {
            framework_items.extend(refs["frameworkReferences"].as_object().into_iter().flat_map(|o| o.keys().cloned()));
        }
    }
    for f in &framework_items {
        if f.starts_with("Microsoft.WindowsDesktop.App") && !frameworks.contains(&"Microsoft.WindowsDesktop.App") {
            frameworks.push("Microsoft.WindowsDesktop.App");
        } else if f == "Microsoft.AspNetCore.App" && !frameworks.contains(&"Microsoft.AspNetCore.App") {
            frameworks.push("Microsoft.AspNetCore.App");
        }
    }
    let mut references = framework_references(&tfm, &frameworks);
    references.extend(package_references(&evaluation, assets.as_ref(), &tfm));
    let mut embed_interop_references = FxHashSet::default();
    let mut aliased_references = FxHashSet::default();
    for item in evaluation.items("Reference").filter(|i| !i.remove) {
        let hint = item.metadata.iter().find(|(k, _)| k.eq_ignore_ascii_case("HintPath")).map(|(_, v)| v.as_str());
        let candidate = normalize(&item.dir.join(hint.unwrap_or(&item.spec).replace('\\', "/")));
        if candidate.extension().is_some_and(|e| e.eq_ignore_ascii_case("dll")) && candidate.is_file() {
            let flag = |name: &str| item.metadata.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str());
            if flag("EmbedInteropTypes").is_some_and(|v| matches!(v.to_ascii_lowercase().as_str(), "true" | "enable" | "yes" | "on")) {
                embed_interop_references.insert(candidate.clone());
            }
            if flag("Aliases").is_some_and(|v| v.split(',').map(str::trim).any(|a| !a.is_empty() && !a.eq_ignore_ascii_case("global"))) {
                aliased_references.insert(candidate.clone());
            }
            references.push(candidate);
        }
    }
    let mut analyzers: Vec<PathBuf> =
        evaluation.items("Analyzer").filter(|i| !i.remove).map(|i| normalize(&i.dir.join(i.spec.replace('\\', "/")))).filter(|p| p.is_file()).collect();
    analyzers.extend(package_analyzers(&evaluation, assets.as_ref(), &tfm));
    analyzers.sort();
    analyzers.dedup();
    let add_modules: Vec<PathBuf> = evaluation
        .items("AddModules")
        .filter(|i| !i.remove)
        .map(|item| normalize(&item.dir.join(item.spec.replace('\\', "/"))))
        .filter(|p| p.is_file())
        .collect();

    let mut defines: FxHashSet<String> =
        evaluation.get("DefineConstants").split([';', ',']).map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect();
    framework_defines(&tfm, &mut defines);

    let mut global_usings: Vec<String> = Vec::new();
    if evaluation.is_true("ImplicitUsings") {
        global_usings.extend(IMPLICIT_USINGS.map(str::to_string));
        if web {
            global_usings.extend(WEB_USINGS.map(str::to_string));
        }
        if evaluation.is_true("UseWindowsForms") {
            global_usings.extend(["System.Drawing", "System.Windows.Forms"].map(str::to_string));
        }
        if evaluation.is_true("UseWPF") {
            global_usings.retain(|u| u != "System.IO" && u != "System.Net.Http");
        }
    }
    for item in evaluation.items("Using") {
        let meta = |n: &str| item.metadata.iter().find(|(k, _)| k.eq_ignore_ascii_case(n)).map(|(_, v)| v.clone());
        if item.remove {
            global_usings.retain(|u| *u != item.spec);
        } else if let Some(alias) = meta("Alias") {
            global_usings.push(format!("{alias} = {}", item.spec));
        } else if meta("Static").is_some_and(|s| s.eq_ignore_ascii_case("true")) {
            global_usings.push(format!("static {}", item.spec));
        } else {
            global_usings.push(item.spec.clone());
        }
    }

    let or = |value: &str, default: &str| if value.is_empty() { default.to_string() } else { value.to_string() };
    let assembly_name = or(evaluation.get("AssemblyName"), &name);
    let root_namespace = or(evaluation.get("RootNamespace"), &name).replace([' ', '-'], "_");
    let (sources, duplicate_sources) = sources(&evaluation, &dir, !sdk.is_empty() || root.children.iter().any(|c| c.name == "Sdk"));
    Ok(ProjectInfo {
        name,
        assembly_name,
        root_namespace,
        lang_version: LangVersion::parse(evaluation.get("LangVersion"), default_lang_version(&tfm)),
        nullable: Nullable::parse(evaluation.get("Nullable")),
        is_executable: evaluation.get("OutputType").to_ascii_lowercase().contains("exe") || web,
        allow_unsafe: evaluation.is_true("AllowUnsafeBlocks"),
        documentation: evaluation.is_true("GenerateDocumentationFile") || !evaluation.get("DocumentationFile").is_empty(),
        defines,
        settings: crate::dotsettings::DotSettings::load(&path),
        markup_words: if sdk.contains("Web") || sdk.contains("Razor") { markup_words(&dir) } else { FxHashSet::default() },
        no_warn: evaluation
            .get("NoWarn")
            .split([';', ','])
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| if s.bytes().all(|b| b.is_ascii_digit()) { format!("CS{s:0>4}") } else { s.to_string() })
            .collect(),
        global_usings,
        sources,
        duplicate_sources,
        references,
        embed_interop_references,
        aliased_references,
        add_modules,
        analyzers,
        project_references: evaluation
            .items("ProjectReference")
            .filter(|i| !i.remove)
            .filter(|i| !i.metadata.iter().any(|(k, v)| k.eq_ignore_ascii_case("ReferenceOutputAssembly") && v.eq_ignore_ascii_case("false")))
            .map(|i| normalize(&i.dir.join(i.spec.replace('\\', "/"))))
            .collect(),
        friends: evaluation.items("InternalsVisibleTo").map(|i| i.spec.clone()).collect(),
        target_framework: tfm,
        properties: evaluation.properties,
        path: Some(path),
        dir,
    })
}

fn sources(evaluation: &Evaluation, dir: &Path, sdk_style: bool) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let explicit_off =
        evaluation.get("EnableDefaultCompileItems").eq_ignore_ascii_case("false") || evaluation.get("EnableDefaultItems").eq_ignore_ascii_case("false");
    let mut files: Vec<PathBuf> = Vec::new();
    if sdk_style && !explicit_off {
        files = walk_sources(dir);
        let excludes = evaluation.get("DefaultItemExcludes");
        if !excludes.is_empty() {
            let set = glob_set(excludes.split(';').map(|p| absolute_glob(dir, p)));
            files.retain(|f| !set.is_match(f));
        }
    }
    for item in evaluation.items("Compile") {
        let pattern = absolute_glob(&item.dir, &item.spec);
        if item.remove {
            let set = glob_set(std::iter::once(pattern));
            files.retain(|f| !set.is_match(f));
        } else if item.spec.contains('*') {
            let base: PathBuf = Path::new(&pattern).components().take_while(|c| !c.as_os_str().to_string_lossy().contains('*')).collect();
            let set = glob_set(std::iter::once(pattern));
            files.extend(walk_sources(&base).into_iter().filter(|f| set.is_match(f)));
        } else {
            files.push(PathBuf::from(pattern));
        }
    }
    files.retain(|f| f.is_file());
    files.sort();
    let mut unique: Vec<PathBuf> = Vec::with_capacity(files.len());
    let mut duplicates = Vec::new();
    for f in files {
        if unique.last() == Some(&f) {
            if duplicates.last() != Some(&f) {
                duplicates.push(f);
            }
        } else {
            unique.push(f);
        }
    }
    (unique, duplicates)
}

fn absolute_glob(dir: &Path, pattern: &str) -> String {
    normalize(&dir.join(pattern.replace('\\', "/"))).display().to_string()
}

fn walk_sources(dir: &Path) -> Vec<PathBuf> {
    let root = dir.to_path_buf();
    let mut out: Vec<PathBuf> = ignore::WalkBuilder::new(dir)
        .standard_filters(false)
        .filter_entry(move |e| {
            let name = e.file_name().to_string_lossy();
            !(e.file_type().is_some_and(|t| t.is_dir())
                && (name.starts_with('.') && e.depth() > 0 || e.path().parent() == Some(&root) && matches!(name.to_ascii_lowercase().as_str(), "bin" | "obj")))
        })
        .build()
        .flatten()
        .map(ignore::DirEntry::into_path)
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("cs")))
        .collect();
    out.sort();
    out
}

fn analyzer_asset(path: &str) -> bool {
    let path = path.replace('\\', "/");
    if !path.ends_with(".dll") || path.ends_with(".resources.dll") {
        return false;
    }
    let Some(rest) = path.strip_prefix("analyzers/dotnet/") else { return false };
    !rest.contains('/') || rest.starts_with("cs/")
}

fn package_analyzers(evaluation: &Evaluation, assets: Option<&serde_json::Value>, tfm: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(assets) = assets {
        let folders: Vec<PathBuf> = assets["packageFolders"].as_object().into_iter().flat_map(|o| o.keys()).map(PathBuf::from).collect();
        for (id, library) in assets["libraries"].as_object().into_iter().flatten() {
            let _ = id;
            let path = library["path"].as_str().unwrap_or("");
            if path.is_empty() {
                continue;
            }
            for file in library["files"].as_array().into_iter().flatten().filter_map(|f| f.as_str()).filter(|f| analyzer_asset(f)) {
                out.extend(folders.iter().map(|f| f.join(path).join(file)).find(|p| p.is_file()));
            }
        }
        return out;
    }
    let Some(root) = nuget_root() else { return out };
    for item in evaluation.items("PackageReference").filter(|i| !i.remove) {
        let id = item.spec.to_ascii_lowercase();
        let version = item
            .metadata
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case("Version") || k.eq_ignore_ascii_case("VersionOverride"))
            .map(|(_, v)| v.clone())
            .or_else(|| evaluation.package_versions.get(&id).cloned())
            .unwrap_or_default();
        let dir = root.join(&id).join(version.trim_matches(['[', ']', '(', ')'])).join("analyzers/dotnet");
        for sub in [dir.join("cs"), dir.clone()] {
            for file in dlls(&sub) {
                if !file.file_name().is_some_and(|n| n.to_string_lossy().ends_with(".resources.dll")) {
                    out.push(file);
                }
            }
        }
    }
    let _ = tfm;
    out
}

fn package_references(evaluation: &Evaluation, assets: Option<&serde_json::Value>, tfm: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(assets) = assets {
        let folders: Vec<PathBuf> = assets["packageFolders"].as_object().into_iter().flat_map(|o| o.keys()).map(PathBuf::from).collect();
        let targets = assets["targets"].as_object();
        let target = targets.and_then(|t| {
            t.iter()
                .filter(|(k, _)| !k.contains('/'))
                .find(|(k, _)| k.eq_ignore_ascii_case(tfm) || normalize_framework(k) == normalize_framework(tfm))
                .or_else(|| t.iter().next())
        });
        for (id, library) in target.and_then(|(_, t)| t.as_object()).into_iter().flatten() {
            if library["type"] != "package" {
                continue;
            }
            let path = assets["libraries"][id]["path"].as_str().unwrap_or("");
            for asset in library["compile"].as_object().into_iter().flat_map(|o| o.keys()) {
                if asset.ends_with(".dll") {
                    out.extend(folders.iter().map(|f| f.join(path).join(asset)).find(|p| p.is_file()));
                }
            }
        }
        return out;
    }
    // Not restored: use direct packages that happen to be in the global cache.
    let Some(root) = nuget_root() else { return out };
    for item in evaluation.items("PackageReference").filter(|i| !i.remove) {
        let id = item.spec.to_ascii_lowercase();
        let version = item
            .metadata
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case("Version") || k.eq_ignore_ascii_case("VersionOverride"))
            .map(|(_, v)| v.clone())
            .or_else(|| evaluation.package_versions.get(&id).cloned())
            .unwrap_or_default();
        let lib = root.join(&id).join(version.trim_matches(['[', ']', '(', ')'])).join("lib");
        let best = std::fs::read_dir(&lib)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                name.starts_with("netstandard") || framework_compatible(tfm, &name)
            })
            .max_by_key(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                (!name.starts_with("netstandard"), framework_version(&name))
            });
        out.extend(best.map(|d| dlls(&d.path())).unwrap_or_default());
    }
    out
}

/// `.NETCoreApp,Version=v8.0` and `net8.0` compare equal.
fn normalize_framework(name: &str) -> (String, Vec<u32>) {
    match name.split_once(",Version=v") {
        Some((id, v)) => (id.to_string(), if id == ".NETFramework" { v.chars().filter_map(|c| c.to_digit(10)).collect() } else { version_key(v) }),
        None => (framework_identifier(name).to_string(), framework_version(name)),
    }
}

/// A project for loose files, using the newest installed framework and implicit usings off.
pub fn ad_hoc(dir: &Path, sources: Vec<PathBuf>) -> ProjectInfo {
    let tfm = newest_framework();
    let mut defines: FxHashSet<String> = ["DEBUG", "TRACE"].map(str::to_string).into_iter().collect();
    framework_defines(&tfm, &mut defines);
    ProjectInfo {
        path: None,
        dir: dir.to_path_buf(),
        name: "<files>".into(),
        assembly_name: "files".into(),
        root_namespace: String::new(),
        lang_version: LangVersion::LATEST,
        nullable: Nullable::default(),
        is_executable: false,
        allow_unsafe: true,
        documentation: false,
        defines,
        no_warn: FxHashSet::default(),
        markup_words: FxHashSet::default(),
        settings: Default::default(),
        global_usings: Vec::new(),
        sources,
        duplicate_sources: Vec::new(),
        references: framework_references(&tfm, &["Microsoft.NETCore.App"]),
        embed_interop_references: FxHashSet::default(),
        aliased_references: FxHashSet::default(),
        add_modules: Vec::new(),
        analyzers: Vec::new(),
        project_references: Vec::new(),
        friends: Vec::new(),
        properties: FxHashMap::default(),
        target_framework: tfm,
    }
}

fn markup_words(dir: &Path) -> FxHashSet<String> {
    let mut out = FxHashSet::default();
    let mut queue = vec![dir.to_path_buf()];
    while let Some(d) = queue.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let (path, name) = (e.path(), e.file_name().to_string_lossy().into_owned());
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                if !matches!(name.as_str(), "obj" | "bin" | "node_modules" | "wwwroot") && !name.starts_with('.') {
                    queue.push(path);
                }
            } else if name.ends_with(".cshtml") || name.ends_with(".razor") {
                let text = std::fs::read_to_string(&path).unwrap_or_default();
                out.extend(text.split(|c: char| !c.is_alphanumeric() && c != '_').filter(|w| !w.is_empty()).map(str::to_string));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conditions_follow_msbuild_semantics() {
        let mut e = Evaluation::default();
        e.set("TargetFramework", "net8.0");
        let check = |c: &str| Condition { text: c, evaluation: &e, dir: Path::new(".") }.or();
        assert!(check("'$(TargetFramework)' == 'NET8.0' and '$(Missing)' == ''"));
        assert!(check("('$(A)' != '' or $(TargetFramework.StartsWith('net8')))"));
        assert!(!check("!$([MSBuild]::IsTargetFrameworkCompatible('$(TargetFramework)', 'net6.0'))"));
    }

    #[test]
    fn framework_versions_order() {
        assert!(framework_version("net472") > framework_version("net48").into_iter().take(1).collect::<Vec<_>>());
        assert!(framework_version("net48") > framework_version("net472"));
        assert_eq!(framework_version("net8.0-windows10.0"), [8]);
    }
}
