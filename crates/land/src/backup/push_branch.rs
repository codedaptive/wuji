use super::{
    checkpoint_answer, checkpoint_intent_closes, checkpoint_op, decide_checkpoint, error_checkpoint,
    intent_close, last_verified_checkpoint, refused_checkpoint,
};
use std::slice::from_ref;
use wuji_api::{GitHistory, GitObjects, GitRemote, LogOps};
use wuji_types::{
    op_label, BranchPush, GitError, IntentClose, Oid, OplogError, PushPlan, PushRef, RemoteIntentOutcome,
};

pub fn push_branch<G: ?Sized + GitRemote + GitHistory + GitObjects, L: ?Sized + LogOps>(
    git: &G, log: &L, remote: &str, plan: PushPlan, actor: &str,
) -> BranchPush {
    if plan.refname.strip_prefix("refs/heads/").unwrap_or_default().is_empty() {
        return refused_checkpoint(&plan.kind, &plan.refname, None);
    }
    run(git, log, remote, &plan, actor).unwrap_or_else(|answer| answer)
}

fn run<G: ?Sized + GitRemote + GitHistory + GitObjects, L: ?Sized + LogOps>(
    git: &G, log: &L, remote: &str, wanted: &PushPlan, actor: &str,
) -> Result<BranchPush, BranchPush> {
    let PushPlan { kind, refname, tip, .. } = wanted;
    let listed = git.ls_remote(remote, from_ref(refname)).map_err(git_failure)?;
    settle(git, log, remote, wanted, &listed)?;
    let id = listed.iter().find(|(_, name)| name == refname).map(|(oid, _)| oid);
    let pushes = plan(git, log, remote, wanted, id)?;
    let op = checkpoint_op(kind, refname, log.new_op_id(), actor, log.unix_now(), &pushes).map_err(git_failure)?;
    match log.open_remote_intent(&op, remote).map_err(log_failure)? {
        RemoteIntentOutcome::Opened(_) => {}
        RemoteIntentOutcome::Repeated(found) | RemoteIntentOutcome::AlreadyOpen(found) => {
            return Err(refused_checkpoint(kind, refname, Some(&found.record)));
        }
    }
    let result = git.push_labelled(remote, &pushes, Some(&op_label(&op.op_id)), pushes.len() == 2)
        .and_then(|outcomes| {
            let names: Vec<_> = pushes.iter().map(|push| push.refname.clone()).collect();
            git.ls_remote(remote, &names).map(|refs| (outcomes, refs))
        });
    match result {
        Ok((outcomes, refs)) => {
            let answer = checkpoint_answer(tip, &pushes, outcomes, &refs);
            let _ = log.close_intent(&op.op_id, intent_close(&op.moves, &refs));
            Ok(answer)
        }
        Err(e) => {
            let _ = log.close_intent(&op.op_id, IntentClose::Failed { refs: Vec::new() });
            Err(git_failure(e))
        }
    }
}

fn settle<G: ?Sized + GitRemote, L: ?Sized + LogOps>(
    git: &G, log: &L, remote: &str, wanted: &PushPlan, listed: &[(Oid, String)],
) -> Result<(), BranchPush> {
    let PushPlan { kind, refname, .. } = wanted;
    let records = log.read_marked_log().map_err(log_failure)?.records;
    let mut closes = checkpoint_intent_closes(&records, kind, remote, refname, listed);
    let mut extra = Vec::new();
    for (_, close) in &closes {
        if let IntentClose::Failed { refs } = close {
            extra.extend(refs.iter().filter(|(name, id)| name != refname && id.is_none()).map(|(name, _)| name.clone()));
        }
    }
    if !extra.is_empty() {
        let mut all = git.ls_remote(remote, &extra).map_err(git_failure)?;
        all.extend_from_slice(listed);
        closes = checkpoint_intent_closes(&records, kind, remote, refname, &all);
    }
    for (id, close) in closes {
        log.close_intent(&id, close).map_err(log_failure)?;
    }
    Ok(())
}

fn plan<G: ?Sized + GitRemote + GitHistory + GitObjects, L: ?Sized + LogOps>(
    git: &G, log: &L, remote: &str, wanted: &PushPlan, id: Option<&Oid>,
) -> Result<Vec<PushRef>, BranchPush> {
    let PushPlan { kind, refname, tip, kept } = wanted;
    let Some(r) = id.filter(|r| *r != tip) else {
        return decide_checkpoint(refname, tip, id, (false, false), None, false, None);
    };
    if git.is_ancestor(r, tip).unwrap_or(false) {
        return decide_checkpoint(refname, tip, id, (true, false), None, false, None);
    }
    let Some(prefix) = kept else {
        let ahead = git.is_ancestor(tip, r).unwrap_or(false);
        return decide_checkpoint(refname, tip, id, (false, ahead), None, false, None);
    };
    let records = log.read_marked_log().map_err(log_failure)?.records;
    let verified = last_verified_checkpoint(&records, kind, remote, refname);
    let present = verified.as_ref() == Some(r) && git.commit_info(r).is_ok();
    let name = format!("{prefix}{}", r.as_str());
    let held = present
        && git.ls_remote(remote, from_ref(&name)).map_err(git_failure)?
            .iter().any(|(oid, found)| *found == name && oid == r);
    decide_checkpoint(refname, tip, id, (false, false), verified.as_ref(), present, Some((name.as_str(), held)))
}

fn git_failure(e: GitError) -> BranchPush {
    error_checkpoint(&e, e.is_unreachable(), e.is_pre_push_refusal())
}

fn log_failure(e: OplogError) -> BranchPush {
    BranchPush::Failed { reason: e.to_string() }
}
