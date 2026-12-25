use wuji_types::{ContentOn, Oid};

pub(crate) struct FolderRemoval {
    pub(crate) branch: String,
    pub(crate) tip: Oid,
    pub(crate) snap: Option<(String, Oid)>,
    pub(crate) keep: Option<(String, String, ContentOn)>,
}
