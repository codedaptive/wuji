use crate::after_publish::find_zone_squash;
use wuji_api::{GitHistory, GitObjects};
use wuji_types::{AfterPublishError, Oid};

pub(crate) fn read_squash_of<G: ?Sized + GitObjects + GitHistory>(
    git: &G,
    origin: &Oid,
    zone_tip: &Oid,
    zone: &str,
) -> Result<Option<(Oid, Oid)>, AfterPublishError> {
    find_zone_squash(
        git,
        git.first_parent_list(zone_tip, origin).map_err(AfterPublishError::Git)?.iter().rev(),
        zone,
        |_, _| Ok(true),
    )
}
