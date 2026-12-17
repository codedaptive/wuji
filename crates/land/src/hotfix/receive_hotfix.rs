use super::{clear_incoming, hotfix_op, origin_rule_gap, HotfixRun, Received};
use crate::evidence::{evidence_for, is_evidence_name, read_evidence_rule};
use crate::landing::{evidence_fetched_op, landing_applied, PublishError};
use gitio::{Git, GitError, Oid};
use oplog::{apply, apply_protected, new_op_id, unix_now, Op, ProtectedRef, RefMove};
use std::path::Path;

pub(crate) fn receive_hotfix(
    run: &HotfixRun<'_>,
    origin: &Git,
    common: &Path,
    lease: Option<&Oid>,
    refname: String,
) -> Result<Received, PublishError> {
    let prefix = format!("refs/wuji/incoming/{}/evidence/", run.hotfix);
    for (oid, incoming) in origin.list_refs(&prefix).map_err(PublishError::Git)? {
        let Some(name) = incoming.rsplit('/').next().filter(|name| is_evidence_name(name)) else { continue };
        let target = format!("refs/wuji/evidence/{}/{name}", run.hotfix);
        if origin.read_ref(&target).map_err(PublishError::Git)?.is_none() {
            let op = evidence_fetched_op(target, oid, run.change_id, run.actor, new_op_id(), unix_now());
            apply(origin, common, &op).map_err(PublishError::Oplog)?;
        }
    }
    let (rule, hotfix) = read_evidence_rule(common)
        .map_err(|reason| PublishError::Git(GitError::refusal(vec![], reason)))?;
    let entries = evidence_for(origin, run.hotfix).map_err(PublishError::Git)?;
    let answer = match origin_rule_gap(rule.as_ref(), hotfix.as_ref(), &entries) {
        Some(refusal) => Received::Refused { refname, refusal },
        None => {
            let op = received_op(run, lease, &refname);
            let protected = [ProtectedRef { refname, by: "publish-hotfix".into() }];
            landing_applied(apply_protected(origin, common, &op, &protected)).map_err(PublishError::Land)?;
            Received::Landed
        }
    };
    clear_incoming(origin, common, run.hotfix, run.change_id, run.actor)?;
    Ok(answer)
}

fn received_op(run: &HotfixRun<'_>, lease: Option<&Oid>, refname: &str) -> Op {
    let kind = "publish-hotfix-received";
    let op_id = new_op_id();
    let at = unix_now();
    if let Some(old) = lease {
        return hotfix_op(kind, run.refs, old, run.hotfix, false, run.change_id, op_id, run.actor, at);
    }
    Op {
        key: format!("{kind}:{refname}:absent:{}:{op_id}", run.hotfix),
        op_id,
        kind: kind.into(),
        actor: run.actor.into(),
        reason: format!("{kind} {} creates {refname} at {}", run.change_id, run.hotfix),
        at,
        moves: vec![RefMove { refname: refname.into(), old: None, new: run.hotfix.clone() }],
    }
}
