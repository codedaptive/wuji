use super::{NEW_BACKUP_REFS, NEW_REFS, OLD_BACKUP_REFS, OLD_REFS};

pub fn renamed_ref_name(old: &str) -> Option<String> {
    [(OLD_REFS, NEW_REFS), (OLD_BACKUP_REFS, NEW_BACKUP_REFS)]
        .iter()
        .find_map(|(from, to)| old.strip_prefix(from).map(|rest| format!("{to}{rest}")))
}
