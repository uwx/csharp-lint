//! Settings ReSharper and Rider keep next to a project or solution in `.DotSettings` files.

use std::path::{Path, PathBuf};

#[derive(Default, Clone, Debug)]
pub struct DotSettings {
    /// Folders, relative to the project and lowercase with `\` between names, that add nothing to the namespace.
    pub skipped_folders: Vec<String>,
    /// Inspection id and severity, in file order.
    pub severities: Vec<(String, String)>,
}

/// `UnusedMember_002EGlobal` stands for `UnusedMember.Global`.
fn unescape(key: &str) -> String {
    let mut out = String::with_capacity(key.len());
    let mut rest = key;
    while let Some(at) = rest.find('_') {
        out.push_str(&rest[..at]);
        let code = rest.get(at + 1..at + 5).and_then(|h| u32::from_str_radix(h, 16).ok()).and_then(char::from_u32);
        out.push(code.unwrap_or('_'));
        rest = &rest[at + if code.is_some() { 5 } else { 1 }..];
    }
    out + rest
}

impl DotSettings {
    fn add(&mut self, text: &str) {
        for entry in text.split("x:Key=\"").skip(1) {
            let Some((key, rest)) = entry.split_once('"') else { continue };
            let value = rest.split_once('>').and_then(|(_, v)| v.split_once('<')).map_or("", |(v, _)| v.trim());
            let item = |prefix: &str| Some(unescape(key.strip_prefix(prefix)?.strip_suffix("/@EntryIndexedValue")?));
            if let Some(folder) = item("/Default/CodeInspection/NamespaceProvider/NamespaceFoldersToSkip/=") {
                self.skipped_folders.retain(|f| *f != folder);
                if value.eq_ignore_ascii_case("true") {
                    self.skipped_folders.push(folder);
                }
            } else if let Some(id) = item("/Default/CodeInspection/Highlighting/InspectionSeverities/=") {
                self.severities.push((id, value.to_string()));
            }
        }
    }

    /// Solution settings from the directories above the project, then the project's own.
    pub fn load(project: &Path) -> DotSettings {
        let mut files: Vec<PathBuf> = Vec::new();
        for dir in project.ancestors().skip(1) {
            let Ok(entries) = std::fs::read_dir(dir) else { continue };
            let mut found: Vec<PathBuf> =
                entries.flatten().map(|e| e.path()).filter(|p| p.to_string_lossy().to_ascii_lowercase().ends_with(".sln.dotsettings")).collect();
            if !found.is_empty() {
                found.sort();
                files = found;
                break;
            }
        }
        let mut own = project.as_os_str().to_owned();
        own.push(".DotSettings");
        files.push(own.into());
        let mut out = DotSettings::default();
        for text in files.iter().filter_map(|f| std::fs::read_to_string(f).ok()) {
            out.add(&text);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn severities_and_skipped_folders_are_read() {
        let mut s = DotSettings::default();
        s.add(
            r#"<s:String x:Key="/Default/CodeInspection/Highlighting/InspectionSeverities/=UnusedMember_002EGlobal/@EntryIndexedValue">DO_NOT_SHOW</s:String>
            <s:Boolean
                x:Key="/Default/CodeInspection/NamespaceProvider/NamespaceFoldersToSkip/=mad_005Crenderer/@EntryIndexedValue">True</s:Boolean>"#,
        );
        assert_eq!(s.severities, [("UnusedMember.Global".to_string(), "DO_NOT_SHOW".to_string())]);
        assert_eq!(s.skipped_folders, ["mad\\renderer"]);
    }
}
