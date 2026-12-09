//! A kept ref's name for a dropped request: `refs/wuji/dropped/<zone>/<request>/<op id>/<leaf>`.

use super::{check_name, PlanError, DROPPED_REF_PREFIX};

/// DROPPED_REF_PREFIX followed by `<zone>/<request>/<op_id>/<leaf>`, after zone and request pass check_name.
/// The op id keeps each drop's refs apart; `leaf` says which tip the ref keeps.
pub(crate) fn dropped_ref(zone: &str, request: &str, op_id: &str, leaf: &str) -> Result<String, PlanError> {
    check_name("zone", zone)?;
    check_name("request", request)?;
    Ok(format!("{DROPPED_REF_PREFIX}{zone}/{request}/{op_id}/{leaf}"))
}
