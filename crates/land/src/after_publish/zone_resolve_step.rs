//! ZoneResolveStep: what resolve_zone_replay does with what it read. A declaration only; decide_zone_resolve_tests
//! exercises it.

use gitio::Oid;
use join::MarkedFile;
use std::path::PathBuf;

/// The one step a zone resolve takes, chosen by decide_zone_resolve.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ZoneResolveStep {
    /// There is no state file: no zone replay is paused in this folder.
    NothingToResolve,
    /// The op already moved the zone to the saved `new_tip`: only remove the state.
    Finish { new_tip: Oid, folder_tree: Oid },
    /// The zone ref is not at the tip the pause read (`actual` is None when the ref is gone).
    Stale { expected: Oid, actual: Option<Oid> },
    /// The continued replay was clean and saved, but the zone has not moved: apply the op, then remove the state.
    Apply { new_tip: Oid, folder_tree: Oid },
    /// First run: write the conflicted tree's versions of the conflicted files into the folder.
    WriteFiles { tree: Oid, files: Vec<PathBuf> },
    /// Next run: these files still hold conflict-marker lines.
    StillMarked(Vec<MarkedFile>),
    /// Next run: take the conflicted paths from the caller's `tree` and continue the replay.
    Continue { tree: Oid },
}
