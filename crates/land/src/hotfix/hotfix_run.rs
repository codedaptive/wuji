//! HotfixRun: what every step of one publish_hotfix_recorded run after its read shares. A bare type with no test of
//! its own: tests/hotfix_zit runs it through every step (publishing.rs, batch.rs, moved_remote.rs, kills.rs).

use crate::squash::LandRefs;
use gitio::{Git, Oid};
use oplog::ChangeId;
use std::path::Path;

/// The repository and its common dir, the branches, the actor; the local origin `origin` (O) as read and the
/// `hotfix` (H) going onto it; whether integration follows the local origin (integration_follows); and the run's
/// one change ID (hotfix_change_id), used for the push intent and every op of the run.
pub(crate) struct HotfixRun<'a> {
    pub git: &'a Git,
    pub common: &'a Path,
    pub refs: &'a LandRefs,
    pub actor: &'a str,
    pub origin: &'a Oid,
    pub hotfix: &'a Oid,
    pub follows: bool,
    pub change_id: &'a ChangeId,
}
