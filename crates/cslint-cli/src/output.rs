//! Report formats.

use crate::Format;
use anyhow::Result;
use cslint_core::lint::{Diagnostic, Severity};
use serde_json::json;
use std::fmt::Write;
use std::path::Path;

/// Path relative to the working directory with forward slashes.
fn relative(path: &Path) -> String {
    let base = std::env::current_dir().unwrap_or_default();
    path.strip_prefix(&base).unwrap_or(path).display().to_string().replace('\\', "/")
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Position in the text as ReSharper counts it, without a byte order mark.
fn offset_utf16(d: &Diagnostic, at: u32) -> usize {
    d.file.text[..at as usize].trim_start_matches('\u{feff}').encode_utf16().count()
}

pub fn render(found: &[Diagnostic], format: Format) -> Result<String> {
    let mut out = String::new();
    match format {
        Format::Default => text(found, &mut out)?,
        Format::Unix | Format::Github => {
            for d in found {
                let (line, col) = d.file.line_col_utf16(d.range.start);
                let (path, line, col) = (relative(&d.file.path), line + 1, col + 1);
                if format == Format::Unix {
                    writeln!(out, "{path}:{line}:{col}: {} [{}/{}]", d.message, d.severity.text(), d.rule.id)?;
                } else {
                    let level = match d.severity {
                        Severity::Error => "error",
                        Severity::Warning => "warning",
                        _ => "notice",
                    };
                    writeln!(out, "::{level} file={path},line={line},col={col},title={}::{}", d.rule.id, d.message.replace('%', "%25"))?;
                }
            }
        }
        Format::Json => {
            let list: Vec<_> = found
                .iter()
                .map(|d| {
                    let ((line, column), (end_line, end_column)) = (d.file.line_col_utf16(d.range.start), d.file.line_col_utf16(d.range.end));
                    json!({ "ruleId": d.rule.id, "severity": d.severity.text(), "message": d.message, "file": relative(&d.file.path),
                        "line": line + 1, "column": column + 1, "endLine": end_line + 1, "endColumn": end_column + 1, "fix": d.fix })
                })
                .collect();
            writeln!(out, "{}", serde_json::to_string_pretty(&list)?)?;
        }
        Format::Sarif => writeln!(out, "{}", serde_json::to_string_pretty(&sarif(found))?)?,
        Format::Xml => {
            writeln!(out, "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<Report ToolsVersion=\"csharp-lint {}\">\n  <Issues>", env!("CARGO_PKG_VERSION"))?;
            for d in found {
                writeln!(
                    out,
                    "    <Issue TypeId=\"{}\" File=\"{}\" Offset=\"{}-{}\" Line=\"{}\" Message=\"{}\" />",
                    escape(&d.rule.id),
                    escape(&relative(&d.file.path)),
                    offset_utf16(d, d.range.start),
                    offset_utf16(d, d.range.end),
                    d.file.line_col(d.range.start).0 + 1,
                    escape(&d.message)
                )?;
            }
            writeln!(out, "  </Issues>\n</Report>")?;
        }
    }
    Ok(out)
}

fn text(found: &[Diagnostic], out: &mut String) -> Result<()> {
    for d in found {
        let (line, col) = d.file.line_col(d.range.start);
        let source = d.file.slice(d.file.line_range(line)).trim_end();
        let gutter = (line + 1).to_string();
        let pad = " ".repeat(gutter.len());
        let shown = source.replace('\t', " ");
        let before = source.get(..col as usize).map_or(0, |s| s.chars().count());
        let end = (d.range.end - d.range.start).min((source.len() as u32).saturating_sub(col)) as usize;
        let width = source.get(col as usize..col as usize + end).map_or(1, |s| s.chars().count()).max(1);
        writeln!(out, "{}[{}]: {}", d.severity.text(), d.rule.id, d.message)?;
        writeln!(out, "{pad}--> {}:{}:{}", relative(&d.file.path), line + 1, before + 1)?;
        writeln!(out, "{gutter} | {shown}\n{pad} | {}{}\n", " ".repeat(before), "^".repeat(width))?;
    }
    let count = |s| found.iter().filter(|d| d.severity == s).count();
    let fixable = found.iter().filter(|d| d.fix.is_some()).count();
    writeln!(
        out,
        "{} error(s), {} warning(s), {} other(s); {fixable} fixable",
        count(Severity::Error),
        count(Severity::Warning),
        found.len() - count(Severity::Error) - count(Severity::Warning)
    )?;
    Ok(())
}

fn sarif(found: &[Diagnostic]) -> serde_json::Value {
    let mut ids: Vec<&str> = found.iter().map(|d| d.rule.id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    let results: Vec<_> = found
        .iter()
        .map(|d| {
            let ((line, column), (end_line, end_column)) = (d.file.line_col_utf16(d.range.start), d.file.line_col_utf16(d.range.end));
            let level = match d.severity {
                Severity::Error => "error",
                Severity::Warning => "warning",
                _ => "note",
            };
            json!({ "ruleId": d.rule.id, "level": level, "message": { "text": d.message }, "locations": [{ "physicalLocation": {
                "artifactLocation": { "uri": relative(&d.file.path) },
                "region": { "startLine": line + 1, "startColumn": column + 1, "endLine": end_line + 1, "endColumn": end_column + 1 } } }] })
        })
        .collect();
    json!({ "version": "2.1.0", "$schema": "https://json.schemastore.org/sarif-2.1.0.json", "runs": [{
        "tool": { "driver": { "name": "csharp-lint", "version": env!("CARGO_PKG_VERSION"),
            "rules": ids.iter().map(|id| json!({ "id": id })).collect::<Vec<_>>() } },
        "results": results }] })
}
