//! Applies non-overlapping fixes to a file.

use super::{Diagnostic, Edit, Safety};

/// An edit that several fixes may share: a no-op that pins an import, or making a type partial.
fn is_shared(edit: &Edit, source: &str) -> bool {
    if edit.range.is_empty() && edit.text == "partial " {
        return true;
    }
    let Some(slice) = source.get(edit.range.start as usize..edit.range.end as usize) else { return false };
    if slice != edit.text {
        return false;
    }
    let text = edit.text.trim_start();
    text.starts_with("using ") || text.starts_with("global using ")
}

/// The field or generated method that an edit adds to a type.
fn added_member(edit: &Edit) -> Option<&str> {
    let text = edit.text.trim().trim_start_matches("private static readonly ");
    if !edit.range.is_empty() {
        None
    } else if text.len() < edit.text.trim().len() {
        text.split_once(" = ")?.0.rsplit(' ').next()
    } else {
        text.rsplit_once("private static partial ")?.1.strip_suffix("();")?.rsplit(' ').next()
    }
}

/// Different members can be added at the same place.
fn both_fit(a: &Edit, b: &Edit) -> bool {
    a.range == b.range && added_member(a).zip(added_member(b)).is_some_and(|(a, b)| a != b)
}

/// Where an edit belongs among sorted ones.
fn place(taken: &[&Edit], edit: &Edit) -> usize {
    taken.partition_point(|t| (t.range.start, t.range.end) <= (edit.range.start, edit.range.end))
}

/// Applies as many fixes as fit; returns the new text and the number of fixes used.
/// A fix is atomic: it is skipped when any of its edits overlaps one already taken.
pub fn apply(text: &str, diagnostics: &[&Diagnostic], max: Safety) -> (String, usize) {
    let mut taken: Vec<&Edit> = Vec::new();
    let mut count = 0;
    for fix in diagnostics.iter().filter_map(|d| d.fix.as_ref()).filter(|f| f.safety <= max) {
        // `taken` is sorted and free of overlaps, so that only the neighbors can clash.
        let clashes = fix.edits.iter().any(|e| {
            if is_shared(e, text) && taken.iter().any(|t| t.range == e.range && t.text == e.text) {
                return false;
            }
            let next = place(&taken, e);
            taken[next.saturating_sub(1)..taken.len().min(next + 1)].iter().any(|t| {
                let empty = e.range.is_empty() || t.range.is_empty();
                if both_fit(e, t) {
                    false
                } else if empty {
                    e.range.start <= t.range.end && t.range.start <= e.range.end
                } else {
                    e.range.start < t.range.end && t.range.start < e.range.end
                }
            })
        });
        if !clashes && !fix.edits.is_empty() {
            for e in &fix.edits {
                if !(is_shared(e, text) && taken.iter().any(|t| t.range == e.range && t.text == e.text)) {
                    taken.insert(place(&taken, e), e);
                }
            }
            count += 1;
        }
    }
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    for e in taken {
        out.push_str(&text[at..e.range.start as usize]);
        out.push_str(&e.text);
        at = e.range.end as usize;
    }
    out.push_str(&text[at..]);
    (out, count)
}
