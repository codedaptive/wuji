//! push_moving: the leased push moving the remote's origin branch from expected to new with the given evidence refs
//! in one atomic push, inside its own op's intent so WUJI_OP rides on it and the guard's pre-push check finds every
//! move listed. Publish's step 1 (push_landing) and a hotfix's (publish_hotfix_checked) both push through it.
//! No sibling unit test: it writes the op log, pushes and reads the remote. Its decisions are push_refusal,
//! decide_refused_push and push_intent_close (push_refusal_tests, decide_refused_push_tests,
//! push_intent_close_tests); push_landed says whether the push landed; publish_push_op builds the intent it opens.
//! Covered by tests/publish_zit: publishing.rs publish_moves_the_remote_then_the_local_origin_and_cleans_up,
//! a_push_refused_with_the_remote_still_at_expected_is_push_refused_and_keeps_the_landing and
//! a_remote_moved_while_the_push_was_refused_answers_origin_moved; kills.rs
//! killed_between_the_steps_recovers_and_the_repeat_publishes_once; evidence.rs
//! publish_checked_publishes_with_both_records_and_the_remote_holds_them (the records pushed with the branch); by
//! tests/land_rit/remote_intents.rs rit_remote_intent_killed_before_push_is_failed_then_a_fresh_attempt_pushes_once
//! (the second intent, closed done); and by tests/hotfix_zit: publishing.rs
//! hotfix_pushes_evidence_and_moves_both_branches_in_one_op, intents.rs open_at_base_is_failed_then_pushed and
//! kills.rs killed_between_push_and_local_move_recovers_once.

use crate::landing::{
    decide_refused_push, publish_push_op, push_intent_close, push_landed, push_refusal, remote_origin, PublishError,
    PushResult,
};
use crate::squash::LandRefs;
use gitio::{Git, Oid, PushLease, PushRef};
use oplog::{close_intent, new_op_id, op_label, open_remote_intent, unix_now, ChangeId, RefMove, RemoteIntentOutcome};
use std::path::Path;

/// Opens the intent publish_push_op builds for the move from `expected` to `new` with `change_id` and `actor`, with
/// each of `evidence`'s creations listed after the branch move (the guard's pre-push check allows an evidence ref
/// only as a creation its open intent lists), with oplog's open_remote_intent, marked with `refs.remote`. Then one
/// atomic push through push_labelled with the op label `WUJI_OP=<op id>` (op_label): new onto the remote's
/// `refs/heads/<origin_branch>` leased at expected, then each evidence ref at its local id leased absent (a remote
/// already holding it at that id is up to date). An intent for this move already open or done (the caller settles
/// open ones first, and a done push is followed by step 2, so neither is expected) is PushIntent naming that record,
/// and nothing is pushed. Every ref pushed or up to date: the answer is Pushed. Any refusal (push_refusal names the
/// ref git refused for its own reason), or a git error (a guard's pre-push refusal arrives as one): the remote is
/// read again, and decide_refused_push decides from what it holds, a remote at or past new (push_landed) counting as
/// at new: at new, Pushed; at expected, the error (PushRefused for a refusal, Git for a git error); anything else,
/// absent included, Moved. The intent is closed once, through close_intent with push_intent_close: done exactly when
/// the push landed (pushed, or the remote at or past new). An error opening the intent is returned with nothing
/// written; an error re-reading the remote, fetching it or closing the intent is returned with the intent left open:
/// in flight and the next run's settle_push_intent closes it from the remote.
#[allow(clippy::too_many_arguments)]
pub(crate) fn push_moving(
    git: &Git,
    common: &Path,
    refs: &LandRefs,
    expected: &Oid,
    new: &Oid,
    change_id: &ChangeId,
    evidence: Vec<(String, Oid)>,
    actor: &str,
) -> Result<PushResult, PublishError> {
    let refname = format!("refs/heads/{}", refs.origin_branch);
    let mut op = publish_push_op(refs, expected, new, change_id, new_op_id(), actor, unix_now());
    let creations = evidence.iter().map(|(refname, oid)| RefMove { refname: refname.clone(), old: None, new: oid.clone() });
    op.moves.extend(creations);
    match open_remote_intent(git, common, &op, &refs.remote).map_err(PublishError::Oplog)? {
        RemoteIntentOutcome::Opened(_) => {}
        RemoteIntentOutcome::AlreadyOpen(found) | RemoteIntentOutcome::Repeated(found) => {
            return Err(PublishError::PushIntent { op_id: found.record.op_id, phase: found.record.phase })
        }
    }
    let branch = PushRef { refname: refname.clone(), new: Some(new.clone()), lease: PushLease::At(expected.clone()) };
    let pushes: Vec<PushRef> = std::iter::once(branch)
        .chain(evidence.into_iter().map(|(refname, oid)| PushRef { refname, new: Some(oid), lease: PushLease::Absent }))
        .collect();
    let (remote, landed, decided) = match git.push_labelled(&refs.remote, &pushes, Some(&op_label(&op.op_id)), true) {
        Ok(outcomes) => match push_refusal(&pushes, outcomes) {
            None => (Some(new.clone()), true, Ok(PushResult::Pushed)),
            Some((refname, refusal)) => refused(git, refs, expected, new, PublishError::PushRefused { refname, refusal })?,
        },
        Err(error) => refused(git, refs, expected, new, PublishError::Git(error))?,
    };
    close_intent(common, &op.op_id, push_intent_close(remote.as_ref(), landed, &refname)).map_err(PublishError::Oplog)?;
    decided
}

type Refused = (Option<Oid>, bool, Result<PushResult, PublishError>);

/// The push did not go through as asked: the remote as read again, whether the push landed (push_landed), and what
/// decide_refused_push makes of it, given new for a remote at or past new.
fn refused(
    git: &Git,
    refs: &LandRefs,
    expected: &Oid,
    new: &Oid,
    failure: PublishError,
) -> Result<Refused, PublishError> {
    let remote = remote_origin(git, refs)?;
    let landed = push_landed(git, refs, remote.as_ref(), expected, new)?;
    let seen = if landed { Some(new) } else { remote.as_ref() };
    let decided = decide_refused_push(seen, expected, new, failure);
    Ok((remote, landed, decided))
}
