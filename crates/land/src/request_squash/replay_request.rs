use crate::request_squash::{SquashRequestAnswer, SquashRequestError};
use crate::squash::{extend_settled, SquashError};
use gitio::{Git, Oid};
use join::{replay_mapped_by_id_settling, JoinError, Receipts, ReplayResult, Settled};

pub(crate) fn replay_request(
    git: &Git,
    taken: &[Oid],
    origin: &Oid,
    receipts: &Receipts,
) -> Result<Result<Settled<Oid>, Settled<SquashRequestAnswer>>, SquashRequestError> {
    let mut running = origin.clone();
    let mut settled = Vec::new();
    for commit in taken {
        let info = git.commit_info(commit).map_err(SquashError::Git)?;
        let parent =
            info.parents.first().ok_or_else(|| SquashRequestError::Join(JoinError::RootCommit(commit.clone())))?;
        let Settled { answer: replay, settled: more } =
            replay_mapped_by_id_settling(git, parent, commit, &running, receipts).map_err(SquashRequestError::Join)?;
        extend_settled(&mut settled, more);
        match replay.result {
            ReplayResult::Clean(new) => running = new,
            ReplayResult::Conflicted { commit, files, .. } => {
                let answer = SquashRequestAnswer::ReplayConflicted { commit, files };
                return Ok(Err(Settled { answer, settled }));
            }
        }
    }
    Ok(Ok(Settled { answer: running, settled }))
}
