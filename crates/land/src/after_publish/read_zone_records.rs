use crate::after_publish::{replay_record_ref, ZoneRecord};
use wuji_api::{GitHistory, GitRefs};
use wuji_types::{AfterPublishError, Oid};

pub(crate) fn read_zone_records<G: ?Sized + GitRefs + GitHistory>(
    git: &G,
    zone: &str,
    held: Option<&Oid>,
) -> Result<Vec<ZoneRecord>, AfterPublishError> {
    let listed = git.list_refs(&replay_record_ref(zone, "")).map_err(AfterPublishError::Git)?;
    listed
        .into_iter()
        .map(|(commit, refname)| {
            let behind = held.map(|held| git.is_ancestor(&commit, held)).transpose().map_err(AfterPublishError::Git)?;
            Ok(ZoneRecord { refname, commit, behind: behind.unwrap_or(false) })
        })
        .collect()
}
