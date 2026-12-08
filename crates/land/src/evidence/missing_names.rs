//! missing_names: which of the rule's items a commit's evidence does not hold. missing_names_tests covers it.

use crate::evidence::{missing_items, EvidenceEntry};

/// Each of `names` (the rule's items), as written and in their order, that the names of the readable records in
/// `entries` do not hold, by missing_items; an unreadable entry never counts.
pub fn missing_names(names: &[String], entries: &[EvidenceEntry]) -> Vec<String> {
    let readable: Vec<String> = entries
        .iter()
        .filter_map(|entry| match entry {
            EvidenceEntry::Record(record) => Some(record.name.clone()),
            EvidenceEntry::Unreadable { .. } => None,
        })
        .collect();
    missing_items(names, &readable)
}
