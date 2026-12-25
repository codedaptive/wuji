use wuji_types::TreeEntryKind;

pub(crate) fn same_mode(walked: Option<TreeEntryKind>, kind: TreeEntryKind) -> bool {
    match walked {
        None => true,
        Some(walked) => walked == kind,
    }
}
