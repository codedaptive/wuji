use crate::after_publish::ZoneReplayPause;
use std::path::PathBuf;
use wuji_types::{MappedCommit, Oid, RefMove};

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
