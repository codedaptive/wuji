use wuji_types::TreeEntryKind;

pub(crate) fn same_mode(walked: Option<TreeEntryKind>, kind: TreeEntryKind, tracked: bool) -> bool {
    match walked {
        None => true,
        Some(TreeEntryKind::File) if tracked && kind == TreeEntryKind::Link => true,
        Some(walked) => walked == kind,
    }
}
