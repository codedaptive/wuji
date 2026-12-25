//! missing_names: which of the rule's items a commit's evidence does not hold. missing_names_tests covers it.

use wuji_types::{missing_items, EvidenceEntry};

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
