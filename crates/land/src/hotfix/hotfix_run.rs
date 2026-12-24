use crate::squash::LandRefs;
use wuji_api::FileSystem;
use wuji_types::{ChangeId, Oid};

pub(crate) struct HotfixRun<'a, G: ?Sized, L: ?Sized, G2: ?Sized, L2> {
    pub git: &'a G,
    pub log: &'a L,
    pub origin: Option<(&'a G2, &'a L2)>,
    pub fs: &'a dyn FileSystem,
    pub refs: &'a LandRefs,
    pub actor: &'a str,
    pub origin_tip: &'a Oid,
    pub hotfix: &'a Oid,
    pub follows: bool,
    pub change_id: &'a ChangeId,
}
