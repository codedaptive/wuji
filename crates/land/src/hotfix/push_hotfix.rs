//! push_hotfix: a hotfix's step 1, the leased push of the hotfix to the remote's origin branch with its evidence refs
//! in one atomic push, inside a remote intent opened as publish's is, so WUJI_OP rides on it and the guard's pre-push
//! check finds every move listed.
//! No sibling unit test: it writes the op log, pushes and reads the remote. Its decisions are push_refusal,
//! decide_refused_push and push_intent_close (their _tests). Covered by tests/hotfix_zit: publishing.rs
//! hotfix_pushes_evidence_and_moves_both_branches_in_one_op (the intent's key and moves, the remote holding the
//! hotfix and its record) and kills.rs killed_between_push_and_local_move_recovers_once (one intent, closed done).

use crate::hotfix::{hotfix_evidence_pushes, HotfixRun};
use crate::landing::{
    decide_refused_push, publish_push_op, push_intent_close, push_landed, push_refusal, remote_origin, PublishError,
    PushResult,
};
use gitio::{Oid, PushLease, PushRef};
use oplog::{close_intent, new_op_id, op_label, open_remote_intent, unix_now, RefMove, RemoteIntentOutcome};

/// Lists the hotfix's evidence refs (hotfix_evidence_pushes). Opens the intent publish_push_op builds for O to H
/// with the run's change ID, each evidence ref's creation listed after the branch move, with oplog's
/// open_remote_intent marked with `refs.remote`; an intent for this move already open or done is PushIntent naming
/// that record, and nothing is pushed. Then one atomic push through push_labelled with the op label: H onto the
/// remote's `refs/heads/<origin_branch>` leased at O, then each evidence ref at its local id leased absent. Every
/// ref pushed or up to date: Pushed. Any refusal (push_refusal), or a git error (a guard's pre-push refusal arrives
/// as one): the remote is read again, a remote at or past H (push_landed) counting as at H, and decide_refused_push
/// decides: at H, Pushed; at O, the error (PushRefused or Git); anything else, absent included, Moved. The intent is
/// closed once with push_intent_close: done exactly when the push landed. An error opening the intent is returned
/// with nothing written; one re-reading the remote or closing the intent leaves it open, for the repeat's
/// settle_hotfix_intent.
pub(crate) fn push_hotfix(run: &HotfixRun<'_>) -> Result<PushResult, PublishError> {
    let (expected, new) = (run.origin, run.hotfix);
    let refname = format!("refs/heads/{}", run.refs.origin_branch);
    let evidence = hotfix_evidence_pushes(run.git, new).map_err(PublishError::Git)?;
    let mut op = publish_push_op(run.refs, expected, new, run.change_id, new_op_id(), run.actor, unix_now());
    let creation = |(refname, oid): &(String, Oid)| RefMove { refname: refname.clone(), old: None, new: oid.clone() };
    op.moves.extend(evidence.iter().map(creation));
    match open_remote_intent(run.git, run.common, &op, &run.refs.remote).map_err(PublishError::Oplog)? {
        RemoteIntentOutcome::Opened(_) => {}
        RemoteIntentOutcome::AlreadyOpen(found) | RemoteIntentOutcome::Repeated(found) => {
            return Err(PublishError::PushIntent { op_id: found.record.op_id, phase: found.record.phase })
        }
    }
    let branch = PushRef { refname: refname.clone(), new: Some(new.clone()), lease: PushLease::At(expected.clone()) };
    let pushes: Vec<PushRef> = std::iter::once(branch)
        .chain(evidence.into_iter().map(|(refname, oid)| PushRef { refname, new: Some(oid), lease: PushLease::Absent }))
        .collect();
    let (remote, landed, decided) =
        match run.git.push_labelled(&run.refs.remote, &pushes, Some(&op_label(&op.op_id)), true) {
            Ok(outcomes) => match push_refusal(&pushes, outcomes) {
                None => (Some(new.clone()), true, Ok(PushResult::Pushed)),
                Some((refname, refusal)) => refused(run, PublishError::PushRefused { refname, refusal })?,
            },
            Err(error) => refused(run, PublishError::Git(error))?,
        };
    close_intent(run.common, &op.op_id, push_intent_close(remote.as_ref(), landed, &refname))
        .map_err(PublishError::Oplog)?;
    decided
}

type Refused = (Option<Oid>, bool, Result<PushResult, PublishError>);

/// The push did not go through as asked: the remote as read again, whether the push landed (push_landed), and what
/// decide_refused_push makes of it, given H for a remote at or past H.
fn refused(run: &HotfixRun<'_>, failure: PublishError) -> Result<Refused, PublishError> {
    let remote = remote_origin(run.git, run.refs)?;
    let landed = push_landed(run.git, run.refs, remote.as_ref(), run.origin, run.hotfix)?;
    let seen = if landed { Some(run.hotfix) } else { remote.as_ref() };
    let decided = decide_refused_push(seen, run.origin, run.hotfix, failure);
    Ok((remote, landed, decided))
}
