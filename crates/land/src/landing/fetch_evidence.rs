use crate::evidence::{evidence_prefix, is_evidence_name};
use crate::landing::{evidence_fetched_op, PublishError};
use crate::squash::LandRefs;
use wuji_api::{GitRefs, GitRemote, LogOps};
use wuji_types::{ChangeId, FetchRefOutcome, Oid};

pub(crate) fn fetch_evidence<G: ?Sized + GitRefs + GitRemote, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    refs: &LandRefs,
    commit: &Oid,
    change_id: &ChangeId,
    actor: &str,
) -> Result<(), PublishError> {
    let prefix = evidence_prefix(commit);
    let listed = git.ls_remote(&refs.remote, &[format!("{prefix}*")]).map_err(PublishError::Git)?;
    for (_, refname) in listed {
        let Some(name) = refname.strip_prefix(&prefix).filter(|name| is_evidence_name(name)) else {
            continue;
        };
        if git.read_ref(&refname).map_err(PublishError::Git)?.is_some() {
            continue;
        }
        let fetched = format!("refs/wuji/fetched/evidence/{commit}/{name}");
        let outcome = git.fetch_ref(&refs.remote, &refname, &fetched).map_err(PublishError::Git)?;
        if outcome == FetchRefOutcome::MissingSource {
            continue;
        }
        let Some(record) = git.read_ref(&fetched).map_err(PublishError::Git)? else {
            continue;
        };
        let op = evidence_fetched_op(refname, record, change_id, actor, log.new_op_id(), log.unix_now());
        log.apply(&op).map_err(PublishError::Oplog)?;
    }
    Ok(())
}
