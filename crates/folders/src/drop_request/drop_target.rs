use wuji_types::Oid;

use crate::plan::KeptOwner;

pub(crate) struct DropTarget {
    pub(crate) head: String,
    pub(crate) tip: Oid,
    pub(crate) joined: bool,
    pub(crate) snap_name: String,
    pub(crate) owner: KeptOwner,
}
