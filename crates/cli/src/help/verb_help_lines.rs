use super::{usage_forms, verb_notes, verb_rows, HelpEntry};
use crate::savings::verb_baseline;

pub fn verb_help_lines(entry: &HelpEntry) -> Vec<String> {
    let mut lines = usage_forms(entry.name);
    lines.extend(verb_rows(entry.name).map(|(_, row)| row.line.to_string()));
    lines.extend(verb_notes(entry.name).iter().map(|note| note.to_string()));
    lines.extend(verb_baseline(entry.name).map(|words| format!("tokens saved is counted against: {words}")));
    lines
}
