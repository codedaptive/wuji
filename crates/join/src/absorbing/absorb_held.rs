use wuji_api::{GitRepo, GitRefs, GitObjects, GitHistory, LogOps};
use super::lines::new_side;
use wuji_types::{AbsorbAnswer, Fold, Left, JoinRunError, Oid};
use super::{
    absorb_check, absorb_op, absorb_plan, absorb_rewrite, own_commits, HomedHunk, OwnSelection, Plan, RewriteRound,
};
use crate::op_applied::op_applied;

#[allow(clippy::too_many_arguments)]
pub(crate) fn absorb_held<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    request_ref: &str,
    t: &Oid,
    held_tip: &Oid,
    held_why: &str,
    base: &Oid,
    tree: &Oid,
    paths: &[String],
    actor: &str,
) -> Result<AbsorbAnswer, JoinRunError> {
    let (all, rewritable) = match own_commits(git, base, t, held_tip).map_err(JoinRunError::Git)? {
        OwnSelection::Merge(commit) => return Ok(AbsorbAnswer::OwnMerge { commit }),
        OwnSelection::Commits { all, rewritable } => (all, rewritable),
    };
    let Plan { texts, hunks, mut left } = absorb_plan(git, base, t, tree, paths, &all, &rewritable, held_why)?;
    let mut active: Vec<&HomedHunk> = hunks.iter().collect();
    let (tip, into) = loop {
        if active.is_empty() {
            return Ok(AbsorbAnswer::NothingToFold { left });
        }
        match absorb_rewrite(git, t, &rewritable, &texts, &active)? {
            RewriteRound::Done { tip, into } => break (tip, into),
            RewriteRound::Drop { hunks: dropped, emptied } => {
                left.extend(dropped.iter().map(|&index| dropped_left(active[index], emptied)));
                let kept = active.into_iter().enumerate().filter(|(index, _)| !dropped.contains(index));
                active = kept.map(|(_, homed)| homed).collect();
            }
        }
    };
    if let Some(mismatch) = absorb_check(git, t, &tip, &texts, &active)? {
        return Ok(mismatch);
    }
    op_applied(log.apply(&absorb_op(request_ref, t, &tip, log.new_op_id(), actor, log.unix_now())))?;
    let folded = active
        .iter()
        .filter_map(|homed| {
            let (_, rewritten) = into.iter().find(|(home, _)| home == &homed.home)?;
            let (start, count) = new_side(&homed.hunk);
            Some(Fold { path: homed.path.clone(), start, count, commit: homed.home.clone(), into: rewritten.clone() })
        })
        .collect();
    Ok(AbsorbAnswer::Absorbed { from: t.clone(), to: tip, folded, left })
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
