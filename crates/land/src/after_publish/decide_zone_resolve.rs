//! decide_zone_resolve: the zone resolve step from the saved state, where the zone ref is now, the marker read and
//! the caller's tree. decide_zone_resolve_tests covers each rule, the precedence between them and when the markers
//! are read.

use crate::after_publish::{ZoneReplayState, ZoneResolveStep};
use gitio::Oid;
use join::MarkedFile;

/// The rules, in this order: no state -> NothingToResolve; a saved new tip the zone ref is already at -> Finish (the
/// op moved it; only the state is left); the zone ref anywhere but the pause's tip -> Stale; a saved new tip ->
/// Apply; files not yet written -> WriteFiles with the pause's tree and files; any file with marker lines ->
/// StillMarked with only those, in order; else Continue with the caller's `tree`. Finish and Apply carry the saved
/// folder tree. `read_marked` is called only when the rules reach the marker check, so a file that cannot be read
/// never stands in the way of an earlier step; its error is returned as it is.
pub(crate) fn decide_zone_resolve<E>(
    state: Option<&ZoneReplayState>,
    zone_now: Option<&Oid>,
    read_marked: impl FnOnce() -> Result<Vec<MarkedFile>, E>,
    tree: &Oid,
) -> Result<ZoneResolveStep, E> {
    let Some(state) = state else {
        return Ok(ZoneResolveStep::NothingToResolve);
    };
    let saved = state.new_tip.clone().zip(state.folder_tree.clone());
    if let Some((new_tip, folder_tree)) = saved.clone().filter(|(new_tip, _)| zone_now == Some(new_tip)) {
        return Ok(ZoneResolveStep::Finish { new_tip, folder_tree });
    }
    if zone_now != Some(&state.pause.tip) {
        return Ok(ZoneResolveStep::Stale { expected: state.pause.tip.clone(), actual: zone_now.cloned() });
    }
    if let Some((new_tip, folder_tree)) = saved {
        return Ok(ZoneResolveStep::Apply { new_tip, folder_tree });
    }
    if !state.files_written {
        return Ok(ZoneResolveStep::WriteFiles { tree: state.pause.tree.clone(), files: state.pause.files.clone() });
    }
    let still: Vec<MarkedFile> = read_marked()?.into_iter().filter(|file| !file.lines.is_empty()).collect();
    if still.is_empty() {
        Ok(ZoneResolveStep::Continue { tree: tree.clone() })
    } else {
        Ok(ZoneResolveStep::StillMarked(still))
    }
}
