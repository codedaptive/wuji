use super::PromoteError;
use gitio::{Git, Oid};

pub(super) fn holds(git: &Git, tip: Option<&Oid>, to: &Oid) -> Result<bool, PromoteError> {
    let Some(tip) = tip else { return Ok(false) };
    Ok(tip == to || git.is_ancestor(to, tip).map_err(PromoteError::Git)?)
}
