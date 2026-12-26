use super::{usage_forms, verb_notes, HelpEntry, HELP_GROUPS};
use crate::savings::verb_baseline;

pub fn verb_help_lines(entry: &HelpEntry) -> Vec<String> {
    let mut lines = usage_forms(entry.name);
    let rows = HELP_GROUPS.iter().flat_map(|group| group.entries).filter(|row| row.name == entry.name);
    lines.extend(rows.map(|row| row.line.to_string()));
    lines.extend(verb_notes(entry.name).iter().map(|note| note.to_string()));
    lines.extend(verb_baseline(entry.name).map(|words| format!("tokens saved is counted against: {words}")));
    lines
}
