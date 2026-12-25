use super::{decide_promote, fetch_branch, holds, promote_op, push_promote};
use crate::landing::push_intent_close;
use wuji_api::{GitFolder, GitHistory, GitRefs, GitRemote, LogOps};
use wuji_types::{open_intents, ApplyOutcome, LandRefs, Oid, PromoteError, Promoted, ProtectedRef};

pub fn promote<G: ?Sized + GitRefs + GitRemote + GitHistory + GitFolder, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    refs: &LandRefs,
    protected: &[String],
    branch: &str,
    commit: &str,
    actor: &str,
) -> Result<Promoted, PromoteError> {
    if !protected.iter().any(|name| name == branch) {
        return Err(PromoteError::NotProtected { branch: branch.into() });
    }
    let to = git.rev_parse(commit).map_err(PromoteError::Git)?
        .ok_or_else(|| PromoteError::NoCommit { commit: commit.into() })?;
    let refname = format!("refs/heads/{branch}");
    let old = git.read_ref(&refname).map_err(PromoteError::Git)?;
    let found = fetch_branch(git, &refs.remote, branch)?;
    settle(git, log, &refs.remote, &refname, found.as_ref())?;
    let (local_holds, local_behind) = ancestry(git, old.as_ref(), &to)?;
    let (remote_holds, remote_behind) = ancestry(git, found.as_ref(), &to)?;
    let plan = decide_promote(old.as_ref(), found.as_ref(), &to, local_holds, local_behind, remote_holds, remote_behind)?;
    if plan.move_local {
        let paths = crate::attached_checkouts(git, branch).map_err(PromoteError::Git)?;
        if !paths.is_empty() {
            return Err(PromoteError::CheckedOut { branch: branch.into(), paths });
        }
    }
    if plan.push {
        push_promote(git, log, &refs.remote, branch, found.as_ref(), &to, actor)?;
    }
    if plan.move_local {
        let op = promote_op(None, &refname, old.as_ref(), &to, log.new_op_id(), actor, log.unix_now());
        let protected = [ProtectedRef { refname, by: "promote".into() }];
        match log.apply_protected(&op, &protected).map_err(PromoteError::Oplog)? {
            ApplyOutcome::Done(_) => {}
            ApplyOutcome::Failed(r) | ApplyOutcome::Repeated(r) => return Err(PromoteError::OpFailed(r)),
        }
    }
    Ok(plan.answer)
}

fn ancestry<G: ?Sized + GitHistory>(git: &G, tip: Option<&Oid>, to: &Oid) -> Result<(bool, bool), PromoteError> {
    let Some(tip) = tip else { return Ok((false, true)) };
    let contains = holds(git, Some(tip), to)?;
    Ok((contains, !contains && git.is_ancestor(tip, to).map_err(PromoteError::Git)?))
}

fn settle<G: ?Sized + GitHistory, L: ?Sized + LogOps>(
    git: &G, log: &L, remote: &str, refname: &str, found: Option<&Oid>,
) -> Result<(), PromoteError> {
    let records: Vec<_> = log.read_marked_log().map_err(PromoteError::Oplog)?.records.into_iter()
        .filter(|m| m.remote.as_deref() == Some(remote) && m.record.kind == "promote-push")
        .map(|m| m.record)
        .collect();
    for intent in open_intents(&records) {
        let Some(movement) = intent.moves.iter().find(|m| m.refname == refname) else { continue };
        let landed = holds(git, found, &movement.new)?;
        log.close_intent(&intent.op_id, push_intent_close(found, landed, refname)).map_err(PromoteError::Oplog)?;
    }
    Ok(())
}
