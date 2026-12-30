//! `#pragma warning`, `[SuppressMessage]`, `// ReSharper disable` and `// csharp-lint-disable` comments.

use super::{Diagnostic, REGISTRY};
use crate::semantic::bind::Model;
use crate::semantic::symbol::{MemberKind, MemberRef, TypeRef};
use crate::semantic::ty::{Ty, TyKind};
use crate::syntax::{DirectiveKind, Field, Kind, Node, SourceFile};
use std::ops::Range;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Source {
    Pragma,
    ReSharper,
    CsharpLint,
}

struct Entry {
    /// `None` covers every rule for a single-line suppression.
    rule: Option<usize>,
    source: Source,
    /// Zero-based inclusive line range.
    from: u32,
    to: u32,
}

#[derive(Default)]
pub struct Suppressions {
    lines: Vec<Entry>,
    /// Declarations with `[SuppressMessage]`.
    spans: Vec<(usize, Range<u32>)>,
}

impl Suppressions {
    pub fn covers(&self, d: &Diagnostic) -> bool {
        let line = d.file.line_col(d.range.start).0;
        let index = |r: usize| d.rule.id == REGISTRY.rules[r].id;
        if self.spans.iter().any(|(r, s)| index(*r) && d.range.start >= s.start && d.range.start < s.end) {
            return true;
        }
        self.lines.iter().any(|e| line >= e.from && line <= e.to && e.rule.is_none_or(|r| d.rule.id == REGISTRY.rules[r].id))
    }

    /// `[SuppressMessage("Category", "Id:Title")]` covers the declaration it is applied to. Applied to the
    /// assembly it covers the declaration named by `Target`, or everything. The compiler ignores it.
    pub fn add_attributes<'a>(&mut self, model: &Model<'a>) {
        for file in &model.project.files {
            let own = std::ptr::eq(*file, model.file);
            for list in file.root().walk().filter(|n| n.is(Kind::AttributeList)) {
                let Some(owner) = list.parent() else { continue };
                let global = owner.is(Kind::CompilationUnit);
                if !own && !global {
                    continue;
                }
                for a in list.find_all(Kind::Attribute) {
                    let name = a.name().map_or("", Node::text);
                    if !matches!(name.rsplit('.').next(), Some("SuppressMessage" | "SuppressMessageAttribute")) {
                        continue;
                    }
                    let text = |n: Node<'a>| n.text().trim_start_matches('@').trim_matches('"').to_string();
                    let args: Vec<Node<'a>> = a.descendants().filter(|n| n.is(Kind::AttributeArgument)).collect();
                    let id = args.iter().filter(|a| a.child(Field::Name).is_none()).nth(1).and_then(|a| a.expr()).map(text);
                    let rule = id.as_deref().and_then(|i| REGISTRY.index(i.split(':').next().unwrap_or(i).trim()));
                    let Some(rule) = rule.filter(|r| REGISTRY.rules[*r].source != "compiler") else { continue };
                    if !global {
                        self.spans.push((rule, owner.range()));
                        continue;
                    }
                    let target = args.iter().find(|a| a.child(Field::Name).is_some_and(|n| n.text() == "Target")).and_then(|a| a.expr()).map(text);
                    let descendants = args
                        .iter()
                        .find(|a| a.child(Field::Name).is_some_and(|n| n.text() == "Scope"))
                        .and_then(|a| a.expr())
                        .map(text)
                        .is_some_and(|scope| scope.eq_ignore_ascii_case("namespaceanddescendants"));
                    match target {
                        None => self.spans.push((rule, 0..u32::MAX)),
                        Some(t) => self.spans.extend(targets(model, &t, descendants).into_iter().map(|r| (rule, r))),
                    }
                }
            }
        }
    }

    /// Applies disable/restore for a list of ids; an empty list means all rules.
    fn toggle(&mut self, ids: &[String], line: u32, disable: bool, source: Source) {
        if ids.is_empty() && !disable {
            for entry in self.lines.iter_mut().filter(|e| e.to == u32::MAX && e.source == source) {
                entry.to = line;
            }
            return;
        }
        // Expanding "all" allows a later restore of one rule without re-enabling
        // every other rule. Unknown ids must not turn into an "all" operation.
        let rules: Vec<usize> = if ids.is_empty() { (0..REGISTRY.rules.len()).collect() } else { ids.iter().filter_map(|i| REGISTRY.index(i)).collect() };
        for rule in rules {
            if disable {
                self.lines.push(Entry { rule: Some(rule), source, from: line, to: u32::MAX });
            } else {
                for e in self.lines.iter_mut().filter(|e| e.to == u32::MAX && e.source == source && e.rule == Some(rule)) {
                    e.to = line;
                }
            }
        }
    }
}

/// Declarations in the file that a documentation id such as `~M:Ns.Type.Method(System.Int32)` names.
fn targets<'a>(model: &Model<'a>, id: &str, descendants: bool) -> Vec<Range<u32>> {
    let id = id.trim_start_matches('~');
    let Some((kind, name)) = id.split_once(':') else { return Vec::new() };
    let plain = name.split('(').next().unwrap_or(name);
    let mut out = Vec::new();
    for (node, t) in model.declared_types() {
        let full = type_id(t);
        if kind == "T" && full == plain
            || kind == "N" && (t.namespace == plain || descendants && t.namespace.strip_prefix(plain).is_some_and(|rest| rest.starts_with('.')))
        {
            out.push(node.range());
        }
        let Some(member) = plain.strip_prefix(&full).and_then(|m| m.strip_prefix('.')).filter(|_| !matches!(kind, "T" | "N")) else { continue };
        for m in t.members().all.iter().filter(|m| member_id(m) == member && matches_target(m, kind, name)) {
            // A field declaration can contain several declarators; a targeted
            // suppression applies only to the named field, not its siblings.
            out.extend(m.decl.filter(|d| node.contains(*d)).map(Node::range));
        }
    }
    out
}

/// Match the complete documentation signature, so suppressing one overload does
/// not suppress its siblings. Unsupported type forms deliberately do not match.
fn matches_target<'a>(member: MemberRef<'a>, kind: &str, target: &str) -> bool {
    let kind_matches = match kind {
        "M" => matches!(
            member.kind,
            MemberKind::Method
                | MemberKind::Constructor
                | MemberKind::StaticConstructor
                | MemberKind::Destructor
                | MemberKind::Operator
                | MemberKind::Conversion
        ),
        "P" => matches!(member.kind, MemberKind::Property | MemberKind::Indexer),
        "F" => matches!(member.kind, MemberKind::Field | MemberKind::EnumMember),
        "E" => member.kind == MemberKind::Event,
        _ => false,
    };
    if !kind_matches {
        return false;
    }
    let params: Option<Vec<String>> = member
        .params
        .iter()
        .map(|p| {
            let mut ty = documentation_type(p.ty)?;
            if p.by_ref() {
                ty.push('@');
            }
            Some(ty)
        })
        .collect();
    let Some(params) = params else { return false };
    let signature = if params.is_empty() { String::new() } else { format!("({})", params.join(",")) };
    let actual = target.find('(').map_or("", |start| target.get(start..).unwrap_or(""));
    let actual = actual.split('~').next().unwrap_or(actual);
    if actual != signature {
        return false;
    }
    target.rsplit_once('~').is_none_or(|(_, result)| documentation_type(member.ty).as_deref() == Some(result))
}

fn documentation_type<'a>(ty: Ty<'a>) -> Option<String> {
    match ty.kind {
        TyKind::Named(def, []) => Some(type_id(def)),
        TyKind::Named(def, args) if def.container.is_none() => {
            let name = type_id(def);
            let name = name.rsplit_once('`').map_or(name.as_str(), |(name, _)| name);
            let args: Option<Vec<String>> = args.iter().map(|t| documentation_type(*t)).collect();
            Some(format!("{name}{{{}}}", args?.join(",")))
        }
        TyKind::Param(param) => Some(format!("{}{ordinal}", if param.of_method { "``" } else { "`" }, ordinal = param.ordinal)),
        TyKind::Array(element, 1) => Some(format!("{}[]", documentation_type(element)?)),
        TyKind::Pointer(element) => Some(format!("{}*", documentation_type(element)?)),
        TyKind::Dynamic => Some("System.Object".into()),
        _ => None,
    }
}

fn type_id<'a>(t: TypeRef<'a>) -> String {
    let outer = match t.container {
        Some(c) => type_id(c) + ".",
        None if t.namespace.is_empty() => String::new(),
        None => format!("{}.", t.namespace),
    };
    let arity = if t.arity > 0 { format!("`{}", t.arity) } else { String::new() };
    format!("{outer}{}{arity}", t.name)
}

fn member_id<'a>(m: MemberRef<'a>) -> String {
    let name = match m.kind {
        MemberKind::Constructor => "#ctor",
        MemberKind::StaticConstructor => "#cctor",
        MemberKind::Indexer => "Item",
        _ => m.name,
    };
    if m.type_params.is_empty() { name.to_string() } else { format!("{name}``{}", m.type_params.len()) }
}

fn ids(text: &str) -> Vec<String> {
    text.split([',', ' ', '\t'])
        .filter(|s| !s.is_empty())
        .map(|s| if s.bytes().all(|b| b.is_ascii_digit()) { format!("CS{s:0>4}") } else { s.to_string() })
        .filter(|s| !s.eq_ignore_ascii_case("all"))
        .collect()
}

/// The next line after `line` that holds code rather than comments or directives.
pub fn next_code_line(file: &SourceFile, line: u32) -> u32 {
    let total = file.text.lines().count() as u32;
    let mut next = line + 1;
    while next <= total {
        let text = file.slice(file.line_range(next)).trim_start_matches('\u{feff}').trim();
        if !text.is_empty() && !text.starts_with("//") && !text.starts_with("/*") && !text.starts_with('*') && !text.starts_with('#') {
            return next;
        }
        next += 1;
    }
    next
}

pub fn collect(file: &SourceFile) -> Suppressions {
    let mut out = Suppressions::default();
    let line_of = |offset| file.line_col(offset).0;
    for d in file.directives.iter().filter(|d| d.active && d.kind == DirectiveKind::Pragma) {
        let mut words = d.argument.splitn(3, char::is_whitespace);
        if words.next() != Some("warning") {
            continue;
        }
        let disable = match words.next() {
            Some("disable") => true,
            Some("restore") => false,
            _ => continue,
        };
        let mut codes = ids(words.next().unwrap_or(""));
        let twins: Vec<String> = codes.iter().filter_map(|c| resharper_twin(c)).map(str::to_string).collect();
        codes.extend(twins);
        out.toggle(&codes, line_of(d.start), disable, Source::Pragma);
    }
    for c in &file.comments {
        let text = file.slice(c.start..c.end).trim_start_matches(['/', '*']).trim_end_matches(['*', '/']).trim();
        let line = line_of(c.start);
        if let Some(rest) = text.strip_prefix("ReSharper ") {
            if let Some(list) = rest.strip_prefix("disable once ") {
                once(&mut out, &ids(list), next_code_line(file, line));
            } else if let Some(list) = rest.strip_prefix("disable ") {
                out.toggle(&ids(list), line, true, Source::ReSharper);
            } else if let Some(list) = rest.strip_prefix("restore ") {
                out.toggle(&ids(list), line, false, Source::ReSharper);
            }
        } else if let Some(rest) = text.strip_prefix("csharp-lint-") {
            let (command, list) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
            // Text after `--` explains the suppression.
            let list = ids(list.split("--").next().unwrap_or(""));
            match command {
                "disable-next-line" => once(&mut out, &list, line + 1),
                "disable-line" => once(&mut out, &list, line),
                "disable" => out.toggle(&list, line, true, Source::CsharpLint),
                "enable" => out.toggle(&list, line, false, Source::CsharpLint),
                _ => {}
            }
        }
    }
    out
}

/// The ReSharper id that repeats a compiler warning.
fn resharper_twin(code: &str) -> Option<&'static str> {
    Some(match code {
        "CS0168" => "UnusedVariable.Compiler",
        "CS0169" => "UnusedField.Compiler",
        "CS0219" => "NotAccessedVariable.Compiler",
        "CS0414" => "NotAccessedField.Compiler",
        "CS0649" => "UnassignedField.Compiler",
        _ => return None,
    })
}

fn once(out: &mut Suppressions, ids: &[String], line: u32) {
    if ids.is_empty() {
        out.lines.push(Entry { rule: None, source: Source::CsharpLint, from: line, to: line });
    }
    for rule in ids.iter().filter_map(|i| REGISTRY.index(i)) {
        out.lines.push(Entry { rule: Some(rule), source: Source::CsharpLint, from: line, to: line });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restoring_one_rule_after_disabling_all_preserves_other_suppressions() {
        let mut suppressions = Suppressions::default();
        suppressions.toggle(&[], 1, true, Source::Pragma);
        suppressions.toggle(&["CA1805".into()], 3, false, Source::Pragma);
        let covered = |id: &str, line| {
            let rule = REGISTRY.index(id).unwrap();
            suppressions.lines.iter().any(|e| e.rule == Some(rule) && e.from <= line && line <= e.to)
        };
        assert!(covered("CA1805", 2));
        assert!(!covered("CA1805", 4));
        assert!(covered("CA1822", 4));
    }

    #[test]
    fn restoring_one_source_does_not_restore_another() {
        let mut suppressions = Suppressions::default();
        let id = vec!["CA1805".to_string()];
        suppressions.toggle(&id, 1, true, Source::Pragma);
        suppressions.toggle(&id, 2, true, Source::CsharpLint);
        suppressions.toggle(&id, 3, false, Source::CsharpLint);
        let rule = REGISTRY.index("CA1805").unwrap();
        assert!(suppressions.lines.iter().any(|e| e.rule == Some(rule) && e.from <= 4 && e.to >= 4));
    }
}
