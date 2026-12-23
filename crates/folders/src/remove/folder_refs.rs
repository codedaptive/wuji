use wuji_types::Oid;

use super::ContentOn;

pub(crate) struct FolderRefs<'a> {
    pub(crate) branch: &'a str,
    pub(crate) tip: &'a Oid,
    pub(crate) snap: Option<(&'a str, &'a Oid)>,
    pub(crate) keep: Option<(&'a str, &'a str, ContentOn)>,
}
