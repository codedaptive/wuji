//! record_and_finish: a resolve's clean finish: records the round's resolutions, then saves and applies the final op.
//! No unit test: it runs git and writes real files. The integration tests in tests/resolution (the replay.rs target)
//! and tests/partner_base cover it: outcomes.rs and folder_trees.rs the clean finish and its folder tree,
//! remembered.rs the entries recorded, recorded_base.rs the base before and after the final op.

use crate::finish_resolve::finish_resolve;
use crate::join_state::JoinState;
use crate::record_resolutions::record_resolutions;
use crate::resolved_folder_tree::resolved_folder_tree;
use crate::save_join_state::save_join_state;
use crate::state_base_after::state_base_after;
use crate::{JoinAnswer, JoinRunError, RequestBase};
use gitio::{Git, Oid};
use std::path::Path;

/// Finishes a resolve whose continued replay came out clean, moving the request ref from `from` to
/// `to`; `path` is the state file. It builds the folder tree from `tree`, the caller's tree (resolved_folder_tree), then records the round's
/// resolutions from `resolved_tree` (record_resolutions; SPEC-join WO-join-5) before the final op, so a refusal
/// building the tree records nothing. It then saves `to` and that tree in the state in `git_dir`, applies the final
/// op naming `actor` (finish_resolve) and answers its Rebased with the base the request now stands on
/// (state_base_after). A refusal at the save leaves the recorded entries and a repeat records them again; one at the op leaves them
/// too, and a repeat finishes from the saved state without recording.
#[allow(clippy::too_many_arguments)] // nine inputs, each a distinct fact of the resolve the final op needs
pub(crate) fn record_and_finish(
    git: &Git,
    git_dir: &Path,
    path: &Path,
    mut state: JoinState,
    tree: &Oid,
    resolved_tree: &Oid,
    from: Oid,
    to: Oid,
    actor: &str,
) -> Result<(JoinAnswer, Option<RequestBase>), JoinRunError> {
    let folder_tree = resolved_folder_tree(git, &state, tree)?;
    record_resolutions(git, &state, resolved_tree)?;
    state.rebased_to = Some(to.clone());
    state.folder_tree = Some(folder_tree.clone());
    save_join_state(git_dir, &state)?;
    finish_resolve(git, path, &state, from, to, Some(folder_tree), actor)
        .map(|answer| (answer, Some(state_base_after(&state))))
}
