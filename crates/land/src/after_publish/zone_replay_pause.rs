//! ZoneReplayPause: one zone's replay paused on a conflict after a publish or a hotfix. A declaration only;
//! tests/after_publish_zit (pausing.rs) and tests/hotfix_zit (pausing.rs) exercise it.

use gitio::Oid;
use join::MappedCommit;
use oplog::RefMove;
use std::path::PathBuf;

/// What after_publish_pausing or after_hotfix_pausing answers beside a zone left in place (its
/// ZoneMove::Conflicted): what a resolve of the paused replay needs to continue it and then move the zone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZoneReplayPause {
    /// The zone's name, as in ZoneRequests.zone.
    pub zone: String,
    /// `refs/heads/zone/<zone>` as the replay read it.
    pub tip: Oid,
    /// The origin the zone was replayed onto.
    pub origin: Oid,
    /// The commit that did not apply (ZoneMove::Conflicted's `commit`).
    pub commit: Oid,
    /// The tip replayed so far: `origin` when the first commit conflicted.
    pub replayed_tip: Oid,
    /// The merged tree holding the conflicts, with conflict markers.
    pub tree: Oid,
    /// The paths left conflicted (ZoneMove::Conflicted's `files`).
    pub files: Vec<PathBuf>,
    /// Every path resolved in earlier rounds of this replay's resolve, first-seen order; empty in the pause
    /// after_publish_pausing or after_hotfix_pausing answers.
    pub resolved: Vec<PathBuf>,
    /// The commits after `commit` still to replay, oldest first.
    pub remaining: Vec<Oid>,
    /// The commits replayed before `commit`, each with the zone commit standing for it, oldest first.
    pub mapped: Vec<MappedCommit>,
    /// The publishing zone's record deletes (published_records for its squash's source); empty for another zone.
    pub deletes: Vec<RefMove>,
    /// One record write per commit of `mapped` (replay_records over `mapped`).
    pub writes: Vec<RefMove>,
}
