use wuji_api::{GitRepo, GitObjects, GitHistory};
use crate::accumulate_paths::accumulate_paths;
use crate::map_steps::map_steps;
use crate::receipts::Receipts;
use crate::remembering::Remembering;
use crate::replay_commit::replay_commit;
use crate::settled::Settled;
use crate::{JoinError, MappedReplay};
use wuji_types::Oid;

pub(crate) fn replay_commits<G: ?Sized + GitRepo + GitObjects + GitHistory>(
    git: &G,
    onto: &Oid,
    start: &Oid,
    commits: &[Oid],
    remembering: Remembering<'_>,
    receipts: &Receipts,
) -> Result<Settled<MappedReplay>, JoinError> {
    let mut settled = Vec::new();
    let answer = map_steps(start, commits, |running, commit| {
        let step = replay_commit(git, onto, running, commit, remembering, receipts)?;
        settled = accumulate_paths(&settled, &step.settled);
        Ok(step.answer)
    })?;
    Ok(Settled { answer, settled })
}
