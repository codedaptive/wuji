//! absorb: absorb's whole flow: read, plan, rewrite in rounds, check, and one op. The caller holds join-<zone> and
//! has run recover; it reads no folder and touches no file. No unit test: it runs git and applies an op; the absorb
//! ZITs in crates/join/tests/absorb/main.rs cover each answer but Mismatch, whose decision mismatch_answer_tests
//! covers as data.

use super::lines::new_side;
use super::{
    absorb_check, absorb_op, absorb_plan, absorb_rewrite, own_commits, AbsorbAnswer, Fold, HomedHunk, Left,
    OwnSelection, Plan, RewriteRound,
};
use crate::op_applied::op_applied;
use crate::JoinRunError;
use gitio::{Git, Oid};
use oplog::{apply, new_op_id, unix_now};

/// Folds the hunks of the folder's fix (`tree`, the snapshot's tree, at `paths`) into the request's own commits
/// since `base` that last touched their lines. T is `request_ref`'s tip (RequestMissing when it has none) and the
/// zone tip is `refs/heads/zone/<zone>`'s (ZoneMissing). An own commit the zone does not hold with more than one
/// parent answers OwnMerge. The plan's homed hunks are rewritten in rounds: each Drop leaves its hunks, with why
/// `the commit that last touched these lines would be emptied` for a home that replays empty and `folding into
/// <home> conflicts with a later commit of this request` for a conflict, and the rewrite is made again without
/// them; with none left the answer is NothingToFold. A rewritten tip whose tree is not T's with every folded hunk
/// applied answers Mismatch and moves nothing. Otherwise one `absorb` op, applied with oplog's apply, moves the
/// request ref from T to the new tip (a ref moved since T: OpFailed), and the answer is Absorbed with one Fold per
/// folded hunk in plan order.
pub fn absorb(
    git: &Git,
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
    let common = git.common_dir().map_err(JoinRunError::Git)?;
    op_applied(apply(git, &common, &absorb_op(request_ref, &t, &tip, new_op_id(), actor, unix_now())))?;
    // Done gave every active hunk's home a rewritten id in `into`, so each active hunk makes one Fold.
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

/// A dropped hunk as Left, named by its new_side lines, with why: its home would be emptied when `emptied`, else
/// folding into its home conflicts.
fn dropped_left(homed: &HomedHunk, emptied: bool) -> Left {
    let (start, count) = new_side(&homed.hunk);
    let why = if emptied {
        "the commit that last touched these lines would be emptied".to_string()
    } else {
        format!("folding into {} conflicts with a later commit of this request", homed.home)
    };
    Left { path: homed.path.clone(), start: Some(start), count: Some(count), why }
}
