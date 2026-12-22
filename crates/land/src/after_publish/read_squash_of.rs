use crate::after_publish::{find_zone_squash, AfterPublishError};
use gitio::{Git, Oid};

pub(crate) fn read_squash_of(
    git: &Git,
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
