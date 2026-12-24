use super::PromoteError;
use wuji_api::GitHistory;
use wuji_types::Oid;

pub(super) fn holds<G: ?Sized + GitHistory>(git: &G, tip: Option<&Oid>, to: &Oid) -> Result<bool, PromoteError> {
    let Some(tip) = tip else { return Ok(false) };
    Ok(tip == to || git.is_ancestor(to, tip).map_err(PromoteError::Git)?)
}
