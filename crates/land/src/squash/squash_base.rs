use crate::squash::SquashError;
use wuji_api::GitHistory;
use wuji_types::Oid;

pub(crate) fn squash_base<G: ?Sized + GitHistory>(git: &G, origin: &Oid, source: &Oid) -> Result<Oid, SquashError> {
    git.merge_base(origin, source)
        .map_err(SquashError::Git)?
        .ok_or_else(|| SquashError::Unrelated { origin: origin.clone(), source: source.clone() })
}
