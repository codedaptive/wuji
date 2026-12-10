//! conflicted_pause: the ZoneReplayPause a conflicted zone replay leaves, built from its parts. No sibling test: a
//! field builder; paused_replay_tests covers it through paused_replay.

use crate::after_publish::ZoneReplayPause;
use gitio::Oid;
use join::MappedCommit;
use oplog::RefMove;
use std::path::PathBuf;

/// The pause of `zone` read at `tip` and replayed onto `origin`, stopped at the conflicted `commit` on
/// `replayed_tip` with `tree` and its conflicted `files`, the paths `resolved` in earlier rounds, the `remaining`
/// commits, the `mapped` commits, and the record `deletes` and `writes` for the zone.
// Twelve arguments: one per ZoneReplayPause field, in its order; paused_replay and continue_zone_replay fill them
// from a fresh replay and from a continued one.
#[allow(clippy::too_many_arguments)]
pub(crate) fn conflicted_pause(
    zone: String,
    tip: Oid,
    origin: Oid,
    commit: Oid,
    replayed_tip: Oid,
    tree: Oid,
    files: Vec<PathBuf>,
    resolved: Vec<PathBuf>,
    remaining: Vec<Oid>,
    mapped: Vec<MappedCommit>,
    deletes: Vec<RefMove>,
    writes: Vec<RefMove>,
) -> ZoneReplayPause {
    ZoneReplayPause { zone, tip, origin, commit, replayed_tip, tree, files, resolved, remaining, mapped, deletes, writes }
}
