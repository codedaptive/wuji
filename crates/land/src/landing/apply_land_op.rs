use crate::landing::{integration_op, landing_applied, resolution_values, Resolution};
use wuji_api::{GitObjects, LogOps};
use wuji_types::{ChangeId, LandError, Oid};

#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_land_op<G: ?Sized + GitObjects, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    integration_ref: &str,
    from: &Oid,
    to: &Oid,
    change_id: &ChangeId,
    actor: &str,
    resolution: Option<&Resolution>,
) -> Result<(), LandError> {
    let op = integration_op("land", integration_ref, from, to, change_id, log.new_op_id(), actor, log.unix_now());
    match resolution {
        None => landing_applied(log.apply(&op)),
        Some(resolution) => {
            let values = resolution_values(git, resolution)?;
            landing_applied(log.apply_with_values(&op, &values).map(|applied| applied.outcome))
        }
    }
}
