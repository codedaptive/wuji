use wuji_api::{FileSystem, GitRepo, GitRefs, GitObjects, GitHistory, LogOps};
use crate::base_values::base_values;
use crate::op_applied::op_applied;
use crate::receipts::Receipts;
use crate::release_op::release_op;
use crate::replay_settling::replay_settling;
use crate::settled::Settled;
use crate::{JoinError, JoinRunError, ReleaseAnswer, ReplayResult, RequestBase};

#[allow(clippy::too_many_arguments)]
pub fn release_partners_settling<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    _zone: &str,
    request_ref: &str,
    base: &RequestBase,
    actor: &str,
    receipts: &Receipts,
) -> Result<Settled<ReleaseAnswer>, JoinRunError> {
    if base.partners.is_empty() {
        return Ok(Settled { answer: ReleaseAnswer::NotOnPartners, settled: Vec::new() });
    }
    let zone_side = git
        .commit_info(&base.base)
        .map_err(JoinRunError::Git)?
        .parents
        .into_iter()
        .next()
        .ok_or_else(|| JoinRunError::Replay(JoinError::RootCommit(base.base.clone())))?;
    let from = git
        .read_ref(request_ref)
        .map_err(JoinRunError::Git)?
        .ok_or_else(|| JoinRunError::RequestMissing(request_ref.to_string()))?;
    let replayed =
        replay_settling(git, fs, &base.base, request_ref, &zone_side, receipts).map_err(JoinRunError::Replay)?;
    let answer = match replayed.answer {
        ReplayResult::Clean(to) => {
            let op = release_op(request_ref, &from, &to, &zone_side, log.new_op_id(), actor, log.unix_now());
            let after = RequestBase { base: zone_side, partners: vec![] };
            let values = base_values(base, &after);
            op_applied(log.apply_with_values(&op, &values).map(|valued| valued.outcome))?;
            ReleaseAnswer::Released { from, to, base: after }
        }
        ReplayResult::Conflicted { files, .. } => ReleaseAnswer::Conflicted { files },
    };
    Ok(Settled { answer, settled: replayed.settled })
}
