use wuji_api::{FileSystem, LogOps};
use crate::base_values::base_values;
use crate::resolution::encode_resolution_value::encode_resolution_value;
use crate::folder_tree_values::folder_tree_values;
use crate::join_state::JoinState;
use crate::join_state_value::join_state_value;
use crate::op_applied::op_applied;
use crate::rebase_op::rebase_op;
use crate::remove_join_state::remove_join_state;
use wuji_types::{JoinAnswer, RequestBase, JoinRunError, Oid};
use std::path::Path;

#[allow(clippy::too_many_arguments)]
pub(crate) fn finish_resolve<L: ?Sized + LogOps>(
    log: &L,
    fs: &dyn FileSystem,
    path: &Path,
    state: &JoinState,
    from: Oid,
    to: Oid,
    folder_tree: Option<Oid>,
    not_replayed: Vec<Oid>,
    after: &RequestBase,
    actor: &str,
) -> Result<JoinAnswer, JoinRunError> {
    let mut values = folder_tree_values(folder_tree.as_ref())
        .map_err(|reason| JoinRunError::StateCorrupt { path: path.to_path_buf(), reason })?;
    values.push(join_state_value(state).map_err(JoinRunError::StatePath)?);
    if let Some(before) = &state.base_before {
        values.extend(base_values(before, after));
    }
    values.extend(state.resolutions.iter().map(encode_resolution_value));
    let op = rebase_op(&state.request_ref, &from, &to, &state.onto, log.new_op_id(), actor, log.unix_now());
    op_applied(log.apply_with_values(&op, &values).map(|valued| valued.outcome))?;
    remove_join_state(fs, path)?;
    Ok(JoinAnswer::Rebased { request_ref: state.request_ref.clone(), from, to, folder_tree, not_replayed })
}
