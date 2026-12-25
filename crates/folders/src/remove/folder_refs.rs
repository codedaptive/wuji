use wuji_types::{ContentOn, Oid};

use crate::plan::KeptOwner;

pub(crate) struct FolderRefs<'a> {
    pub(crate) branch: &'a str,
    pub(crate) tip: &'a Oid,
    pub(crate) snap: Option<(&'a str, &'a Oid)>,
    pub(crate) keep: Option<(&'a KeptOwner, ContentOn)>,
}
