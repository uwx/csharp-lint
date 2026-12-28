//! Applies non-overlapping fixes to a file.

use super::{Diagnostic, Edit, Safety};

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
            let next = place(&taken, e);
            taken[next.saturating_sub(1)..taken.len().min(next + 1)].iter().any(|t| {
                let empty = e.range.is_empty() || t.range.is_empty();
                if empty { e.range.start <= t.range.end && t.range.start <= e.range.end } else { e.range.start < t.range.end && t.range.start < e.range.end }
            })
        });
        if !clashes && !fix.edits.is_empty() {
            for e in &fix.edits {
                taken.insert(place(&taken, e), e);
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
