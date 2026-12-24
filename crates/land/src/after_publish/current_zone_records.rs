use crate::after_publish::{replay_record_ref, ZoneRecord};
use wuji_api::GitRefs;
use wuji_types::GitError;

pub(crate) fn current_zone_records<G: ?Sized + GitRefs>(git: &G, zone: &str) -> Result<Vec<ZoneRecord>, GitError> {
    let listed = git.list_refs(&replay_record_ref(zone, ""))?;
    Ok(listed.into_iter().map(|(commit, refname)| ZoneRecord { refname, commit, behind: false }).collect())
}
