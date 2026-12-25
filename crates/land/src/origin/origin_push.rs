use super::IncomingLayout;
use wuji_types::{ChangeId, LandRefs, Oid};

pub(crate) struct OriginPush<'a> {
    pub refs: &'a LandRefs,
    pub actor: &'a str,
    pub change_id: &'a ChangeId,
    pub expected: &'a Oid,
    pub new: &'a Oid,
    pub verb: &'a str,
    pub layout: IncomingLayout,
}
