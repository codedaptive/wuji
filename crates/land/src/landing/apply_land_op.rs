//! apply_land_op: the one `land` op that moves integration for a new landing or a resumed one, with a landing on a
//! resolution's values.
//! No unit test: it writes the op log and moves a ref. Covered by the landing_zit tests in landing.rs and kills.rs
//! (a plain landing's op), and resolution.rs: resolved_landing_records_tree_state_op_and_attribution (a resolved
//! landing's values) and killed_resolved_landing_resumes_with_values_via_plain_landing (a resume's values).

use crate::landing::{integration_op, landing_applied, resolution_values, LandError, Resolution};
use gitio::{Git, Oid};
use oplog::{apply, apply_with_values, new_op_id, unix_now, ChangeId};
use std::path::Path;

/// Builds integration_op("land", ...) moving `integration_ref` from `from` to `to`, named after `change_id`, with a
/// fresh op id, and applies it under `common`: with no resolution through apply, so a plain landing's records carry
/// no values; with one through apply_with_values with resolution_values. landing_applied judges the
/// outcome.
// Eight arguments: the op's ref, move, change ID and actor, where it is logged, and the resolution it records.
#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_land_op(
    git: &Git,
    common: &Path,
    integration_ref: &str,
    from: &Oid,
    to: &Oid,
    change_id: &ChangeId,
    actor: &str,
    resolution: Option<&Resolution>,
) -> Result<(), LandError> {
    let op = integration_op("land", integration_ref, from, to, change_id, new_op_id(), actor, unix_now());
    match resolution {
        None => landing_applied(apply(git, common, &op)),
        Some(resolution) => {
            let values = resolution_values(git, resolution)?;
            landing_applied(apply_with_values(git, common, &op, &values).map(|applied| applied.outcome))
        }
    }
}
