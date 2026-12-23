use crate::evidence::EvidenceEntry;

pub(crate) fn held_entries(mut origin: Vec<EvidenceEntry>, carried: Vec<EvidenceEntry>) -> Vec<EvidenceEntry> {
    let held = origin.len();
    for entry in carried {
        if !origin[..held].iter().any(|existing| name(existing) == name(&entry)) {
            origin.push(entry);
        }
    }
    origin
}

fn name(entry: &EvidenceEntry) -> &str {
    match entry {
        EvidenceEntry::Record(record) => &record.name,
        EvidenceEntry::Unreadable { name, .. } => name,
    }
}
