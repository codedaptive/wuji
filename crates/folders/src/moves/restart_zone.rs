//! Inputs for restarting a standing zone at a published commit.

use std::path::Path;

use gitio::Oid;
use oplog::ProtectedRef;

/// The caller holds join-<zone> after recovery. Paths include the configured root files.
pub struct RestartZone<'a> {
    pub zone: &'a str,
    pub start: &'a Oid,
    pub origin_branch: &'a str,
    pub paths: &'a [String],
    pub actor: &'a str,
    pub key: Option<&'a str>,
    pub protected: &'a [ProtectedRef],
    pub receipts: &'a dyn Fn(&Path) -> bool,
}
