use wuji_api::{GitRepo, GitRefs, GitObjects, GitHistory, LogOps};
use super::lines::new_side;
use super::{
    absorb_check, absorb_op, absorb_plan, absorb_rewrite, own_commits, AbsorbAnswer, Fold, HomedHunk, Left,
    OwnSelection, Plan, RewriteRound,
};
use crate::op_applied::op_applied;
use crate::JoinRunError;
use wuji_types::Oid;

#[allow(clippy::too_many_arguments)]
pub fn absorb<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    zone: &str,
    request_ref: &str,
    base: &Oid,
    tree: &Oid,
    paths: &[String],
    actor: &str,
) -> Result<AbsorbAnswer, JoinRunError> {
    let t = git
        .read_ref(request_ref)
        .map_err(JoinRunError::Git)?
        .ok_or_else(|| JoinRunError::RequestMissing(request_ref.to_string()))?;
    let zone_ref = format!("refs/heads/zone/{zone}");
    let zone_tip =
        git.read_ref(&zone_ref).map_err(JoinRunError::Git)?.ok_or(JoinRunError::ZoneMissing(zone_ref))?;
    let (all, rewritable) = match own_commits(git, base, &t, &zone_tip).map_err(JoinRunError::Git)? {
        OwnSelection::Merge(commit) => return Ok(AbsorbAnswer::OwnMerge { commit }),
        OwnSelection::Commits { all, rewritable } => (all, rewritable),
    };
    let Plan { texts, hunks, mut left } = absorb_plan(git, base, &t, tree, paths, &all, &rewritable)?;
    let mut active: Vec<&HomedHunk> = hunks.iter().collect();
    let (tip, into) = loop {
        if active.is_empty() {
            return Ok(AbsorbAnswer::NothingToFold { left });
        }
        match absorb_rewrite(git, &t, &rewritable, &texts, &active)? {
            RewriteRound::Done { tip, into } => break (tip, into),
            RewriteRound::Drop { hunks: dropped, emptied } => {
                left.extend(dropped.iter().map(|&index| dropped_left(active[index], emptied)));
                let kept = active.into_iter().enumerate().filter(|(index, _)| !dropped.contains(index));
                active = kept.map(|(_, homed)| homed).collect();
            }
        }
    };
    if let Some(mismatch) = absorb_check(git, &t, &tip, &texts, &active)? {
        return Ok(mismatch);
    }
    op_applied(log.apply(&absorb_op(request_ref, &t, &tip, log.new_op_id(), actor, log.unix_now())))?;
    let folded = active
        .iter()
        .filter_map(|homed| {
            let (_, rewritten) = into.iter().find(|(home, _)| home == &homed.home)?;
            let (start, count) = new_side(&homed.hunk);
            Some(Fold { path: homed.path.clone(), start, count, commit: homed.home.clone(), into: rewritten.clone() })
        })
        .collect();
    Ok(AbsorbAnswer::Absorbed { from: t, to: tip, folded, left })
}

fn dropped_left(homed: &HomedHunk, emptied: bool) -> Left {
    let (start, count) = new_side(&homed.hunk);
    let why = if emptied {
        "the commit that last touched these lines would be emptied".to_string()
    } else {
        format!("folding into {} conflicts with a later commit of this request", homed.home)
    };
    Left { path: homed.path.clone(), start: Some(start), count: Some(count), why }
}
