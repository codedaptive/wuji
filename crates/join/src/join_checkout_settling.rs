use wuji_api::{FileSystem, GitRepo, GitRefs, GitObjects, GitHistory, LogOps};
use crate::join_recording::join_recording;
use crate::nothing_of_its_own::nothing_of_its_own;
use wuji_types::{BaseJoinAnswer, JoinAnswer, JoinRunError, Oid, Receipts, RequestBase, Settled};
use std::path::Path;

#[allow(clippy::too_many_arguments)]
pub fn join_checkout_settling<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    folder: &Path,
    parent_ref: &str,
    branch_ref: &str,
    base: &Oid,
    actor: &str,
    receipts: &Receipts,
) -> Result<Settled<BaseJoinAnswer>, JoinRunError> {
    let parent_tip = git
        .read_ref(parent_ref)
        .map_err(JoinRunError::Git)?
        .ok_or_else(|| JoinRunError::ZoneMissing(parent_ref.to_string()))?;
    let branch_tip = git
        .read_ref(branch_ref)
        .map_err(JoinRunError::Git)?
        .ok_or_else(|| JoinRunError::RequestMissing(branch_ref.to_string()))?;
    if !git.is_ancestor(&branch_tip, &parent_tip).map_err(JoinRunError::Git)?
        && nothing_of_its_own(git, base, &branch_tip)?
    {
        let answer = BaseJoinAnswer::NothingToJoin { base: RequestBase { base: base.clone(), partners: vec![] } };
        return Ok(Settled { answer, settled: Vec::new() });
    }
    let before = RequestBase { base: base.clone(), partners: vec![] };
    let joined =
        join_recording(git, log, fs, folder, parent_ref, branch_ref, actor, Some(base), Some(&before), None, receipts)?;
    let answer = match joined.answer {
        JoinAnswer::Rebased { request_ref, from, to, .. } => BaseJoinAnswer::Rebased {
            request_ref,
            from,
            to,
            base: RequestBase { base: parent_tip, partners: vec![] },
        },
        answer => BaseJoinAnswer::Plain(answer),
    };
    Ok(Settled { answer, settled: joined.settled })
}
