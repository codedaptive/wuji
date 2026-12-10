//! finish_resolve: a resolve's final step: the one op that moves the request ref, then the state's removal.
//! No unit test: it applies an op and removes a real file; rebase_op_tests, op_applied_tests,
//! folder_tree_values_tests, join_state_value_tests, base_values_tests, state_base_after_tests and
//! encode_resolution_value_tests cover its parts. resolve_on_base.rs's header lists the integration cases;
//! tests/resolution/put_back.rs covers the resolution values, after a clean finish and after a refused final op.

use crate::base_values::base_values;
use crate::encode_resolution_value::encode_resolution_value;
use crate::folder_tree_values::folder_tree_values;
use crate::join_state::JoinState;
use crate::join_state_value::join_state_value;
use crate::op_applied::op_applied;
use crate::rebase_op::rebase_op;
use crate::remove_join_state::remove_join_state;
use crate::state_base_after::state_base_after;
use crate::{JoinAnswer, JoinRunError};
use gitio::{Git, Oid};
use oplog::{apply_with_values, new_op_id, unix_now};
use std::path::Path;

/// Moves the request ref from `from` to `to` by one op, as join's rebase does, recording in its values through
/// apply_with_values `folder_tree` under FOLDER_TREE and then the state as wuji-join.json held it before the
/// final run under JOIN_STATE, then, when the state has a base before (a join_on_base_with_settling pause), base_values(that base
/// before, state_base_after(state)) under BASE_BEFORE and BASE_AFTER, and last one `resolution <key>` value per pair
/// of `state.resolutions`, in the list's order (encode_resolution_value; SPEC-join WO-join-5); then removes the
/// state at `path` and answers Rebased with that folder_tree. A repeat after a refused op is given the saved state,
/// so it names the same pairs.
/// With no folder_tree it refuses as StateCorrupt, and with a conflicted path that is not UTF-8 as StatePath; both
/// refusals come before the op, so the state is kept and nothing moves.
pub(crate) fn finish_resolve(
    git: &Git,
    path: &Path,
    state: &JoinState,
    from: Oid,
    to: Oid,
    folder_tree: Option<Oid>,
    actor: &str,
) -> Result<JoinAnswer, JoinRunError> {
    let mut values = folder_tree_values(folder_tree.as_ref())
        .map_err(|reason| JoinRunError::StateCorrupt { path: path.to_path_buf(), reason })?;
    values.push(join_state_value(state).map_err(JoinRunError::StatePath)?);
    if let Some(before) = &state.base_before {
        values.extend(base_values(before, &state_base_after(state)));
    }
    values.extend(state.resolutions.iter().map(encode_resolution_value));
    let common = git.common_dir().map_err(JoinRunError::Git)?;
    let op = rebase_op(&state.request_ref, &from, &to, &state.onto, new_op_id(), actor, unix_now());
    op_applied(apply_with_values(git, &common, &op, &values).map(|valued| valued.outcome))?;
    remove_join_state(path)?;
    Ok(JoinAnswer::Rebased { request_ref: state.request_ref.clone(), from, to, folder_tree })
}
