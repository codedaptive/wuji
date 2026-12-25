use wuji_api::{GitRefs, GitHistory};
use crate::unpinned::unpinned;
use crate::{PartnerName, PartnerSide};
use wuji_types::{GitError, JoinRunError, Oid};

pub fn cut_partner_side<G: ?Sized + GitRefs + GitHistory>(git: &G, name: &PartnerName, pin: Option<&str>) -> Result<Option<PartnerSide>, JoinRunError> {
    if let Some(pin) = pin {
        if Oid::parse(pin).is_err() {
            return Ok(None);
        }
        let zone_ref = format!("refs/heads/zone/{}", name.zone);
        let zone = git.read_ref(&zone_ref).map_err(JoinRunError::Git)?;
        let Some(commit) = git.rev_parse(pin).map_err(JoinRunError::Git)? else {
            return Ok(None);
        };
        if !reachable(git, &name.zone, zone, &commit).map_err(JoinRunError::Git)? {
            return Ok(None);
        }
        return Ok(Some(PartnerSide {
            tip: commit,
            as_zone: None,
        }));
    }
    unpinned(git, name).map(Some)
}

fn reachable<G: ?Sized + GitRefs + GitHistory>(git: &G, zone: &str, tip: Option<Oid>, commit: &Oid) -> Result<bool, GitError> {
    if let Some(tip) = tip {
        if git.is_ancestor(commit, &tip)? {
            return Ok(true);
        }
    }
    let prefix = format!("refs/heads/req/{zone}/");
    for (tip, branch) in git.list_refs(&prefix)? {
        if branch
            .strip_prefix(&prefix)
            .is_some_and(|r| !r.is_empty() && !r.contains('/'))
            && git.is_ancestor(commit, &tip)?
        {
            return Ok(true);
        }
    }
    Ok(false)
}
