use wuji_api::{GitHistory, GitObjects, GitRefs, GitRemote, LogOps};

use super::{finish_run, open_line, settle_line, sweep_scratch, ReleaseRun};
use crate::release::plan::{AddReleaseAnswer, AddReleaseRequest, ReleaseError};
use crate::squash::LandRefs;

pub fn add_release<G, L>(
    git: &G,
    log: &L,
    refs: &LandRefs,
    request: &AddReleaseRequest,
) -> Result<AddReleaseAnswer, ReleaseError>
where
    G: ?Sized + GitRefs + GitHistory + GitRemote + GitObjects,
    L: LogOps,
{
    let mut run = ReleaseRun {
        op_id: log.new_op_id(),
        actor: request.actor.clone(),
        dry_run: request.dry_run,
        ..ReleaseRun::default()
    };
    let end = match settle_line(git, log, refs, request, &mut run)? {
        Ok(line) => {
            let result = open_line(git, log, &mut run, &line);
            let cleanup = sweep_scratch(git, &run.op_id, &run.fetched);
            let end = result?;
            cleanup.map_err(ReleaseError::Git)?;
            end
        }
        Err(end) => end,
    };
    finish_run(log, run, end)
}
