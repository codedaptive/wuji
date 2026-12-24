use crate::after_publish::{ZoneReplayState, ZoneResolveStep};
use wuji_types::{MarkedFile, Oid};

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
