use crate::squash_part::ZoneCommit;
use wuji_types::Oid;

pub(crate) fn request_taken_commits(
    zone: &[ZoneCommit],
    request: &str,
    own: &[(Oid, bool)],
) -> Result<Vec<Oid>, Oid> {
    let taken: Vec<(&Oid, bool)> = zone
        .iter()
        .filter(|c| c.request.as_deref() == Some(request))
        .map(|c| (&c.commit, c.merge))
        .chain(own.iter().map(|(commit, merge)| (commit, *merge)))
        .collect();
    match taken.iter().find(|(_, merge)| *merge) {
        Some((commit, _)) => Err((*commit).clone()),
        None => Ok(taken.into_iter().map(|(commit, _)| commit.clone()).collect()),
    }
}
