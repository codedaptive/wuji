use super::{decide_promote, fetch_branch, holds, promote_op, push_promote, PromoteError, Promoted};
use crate::landing::push_intent_close;
use crate::LandRefs;
use gitio::{Git, Oid};
use oplog::{apply_protected, close_intent, open_intents, read_marked_log, ApplyOutcome, ProtectedRef};
use std::path::Path;

pub fn promote(
    git: &Git,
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
    let common = git.common_dir().map_err(PromoteError::Git)?;
    settle(git, &common, &refs.remote, &refname, found.as_ref())?;
    let (local_holds, local_behind) = ancestry(git, old.as_ref(), &to)?;
    let (remote_holds, remote_behind) = ancestry(git, found.as_ref(), &to)?;
    let plan = decide_promote(old.as_ref(), found.as_ref(), &to, local_holds, local_behind, remote_holds, remote_behind)?;
    if plan.push {
        push_promote(git, &common, &refs.remote, branch, found.as_ref(), &to, actor)?;
    }
    if plan.move_local {
        let op = promote_op(None, &refname, old.as_ref(), &to, actor);
        let protected = [ProtectedRef { refname, by: "promote".into() }];
        return match apply_protected(git, &common, &op, &protected).map_err(PromoteError::Oplog)? {
            ApplyOutcome::Done(_) => Ok(Promoted::Moved { from: old, to, pushed: plan.push }),
            ApplyOutcome::Failed(r) | ApplyOutcome::Repeated(r) => Err(PromoteError::OpFailed(r)),
        };
    }
    Ok(if plan.push { Promoted::Pushed { from: found, to } } else { Promoted::Held { to } })
}

fn ancestry(git: &Git, tip: Option<&Oid>, to: &Oid) -> Result<(bool, bool), PromoteError> {
    let Some(tip) = tip else { return Ok((false, true)) };
    let contains = holds(git, Some(tip), to)?;
    Ok((contains, !contains && git.is_ancestor(tip, to).map_err(PromoteError::Git)?))
}

fn settle(git: &Git, common: &Path, remote: &str, refname: &str, found: Option<&Oid>) -> Result<(), PromoteError> {
    let records: Vec<_> = read_marked_log(common).map_err(PromoteError::Oplog)?.records.into_iter()
        .filter(|m| m.remote.as_deref() == Some(remote) && m.record.kind == "promote-push")
        .map(|m| m.record)
        .collect();
    for intent in open_intents(&records) {
        let Some(movement) = intent.moves.iter().find(|m| m.refname == refname) else { continue };
        let landed = holds(git, found, &movement.new)?;
        close_intent(common, &intent.op_id, push_intent_close(found, landed, refname)).map_err(PromoteError::Oplog)?;
    }
    Ok(())
}
