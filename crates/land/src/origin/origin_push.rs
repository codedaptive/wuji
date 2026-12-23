use super::IncomingLayout;
use crate::squash::LandRefs;
use gitio::{Git, Oid};
use oplog::ChangeId;
use std::path::Path;

pub(crate) struct OriginPush<'a> {
    pub git: &'a Git,
    pub common: &'a Path,
    pub refs: &'a LandRefs,
    pub actor: &'a str,
    pub change_id: &'a ChangeId,
    pub expected: &'a Oid,
    pub new: &'a Oid,
    pub verb: &'a str,
    pub layout: IncomingLayout,
}
