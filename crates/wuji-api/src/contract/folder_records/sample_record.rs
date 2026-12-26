use wuji_types::{FolderKind, FolderRecord, Oid};

pub(crate) fn sample_record(kind: FolderKind, request: Option<&str>, base: Oid) -> FolderRecord {
    FolderRecord {
        kind,
        zone: "red".into(),
        request: request.map(Into::into),
        base,
        work_order_paths: vec!["src".into()],
        needed_paths: vec![],
        parent: None,
    }
}
