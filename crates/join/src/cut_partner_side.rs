//! Read an explicit cut from branch refs. A request can still be open when its zone has advanced past it.
//! A pin is resolved once and must be reachable from a branch of this exact zone.

use crate::replay_git::ReplayGit;
use crate::{JoinRunError, PartnerName, PartnerSide};
use gitio::{Git, GitError, Oid};

/// None means an unknown or unrelated pin. Never substitute a moving tip for a pin.
pub fn cut_partner_side(git: &Git, name: &PartnerName, pin: Option<&str>) -> Result<Option<PartnerSide>, JoinRunError> {
    cut_in(git, name, pin)
}

fn cut_in(git: &impl ReplayGit, name: &PartnerName, pin: Option<&str>) -> Result<Option<PartnerSide>, JoinRunError> {
    if let Some(pin) = pin {
        let zone_ref = format!("refs/heads/zone/{}", name.zone);
        let zone = git.read_ref(&zone_ref).map_err(JoinRunError::Git)?;
        let Some(commit) = git.rev_parse(pin).map_err(JoinRunError::Git)? else {
            return Ok(None);
        };
        if !commit.as_str().starts_with(pin) || !reachable(git, &name.zone, zone, &commit).map_err(JoinRunError::Git)? {
            return Ok(None);
        }
        return Ok(Some(PartnerSide {
            tip: commit,
            as_zone: None,
        }));
    }
    unpinned(git, name).map(Some)
}

pub(crate) fn unpinned(git: &impl ReplayGit, name: &PartnerName) -> Result<PartnerSide, JoinRunError> {
    let zone_ref = format!("refs/heads/zone/{}", name.zone);
    let zone = git
        .read_ref(&zone_ref)
        .map_err(JoinRunError::Git)?
        .ok_or(JoinRunError::ZoneMissing(zone_ref))?;
    let Some(request) = &name.request else {
        return Ok(PartnerSide {
            tip: zone,
            as_zone: None,
        });
    };
    let branch = format!("refs/heads/req/{}/{request}", name.zone);
    Ok(match git.read_ref(&branch).map_err(JoinRunError::Git)? {
        Some(tip) => PartnerSide { tip, as_zone: None },
        None => PartnerSide {
            tip: zone,
            as_zone: Some("joined or gone".into()),
        },
    })
}

fn reachable(git: &impl ReplayGit, zone: &str, tip: Option<Oid>, commit: &Oid) -> Result<bool, GitError> {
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

#[cfg(test)]
#[path = "cut_partner_side_tests.rs"]
mod tests;
