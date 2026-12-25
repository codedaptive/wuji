use wuji_types::{ContentOn, Oid};

use crate::plan::KeptOwner;

pub(crate) struct FolderRemoval {
    pub(crate) branch: String,
    pub(crate) tip: Oid,
    pub(crate) snap: Option<(String, Oid)>,
    pub(crate) keep: Option<(KeptOwner, ContentOn)>,
}
