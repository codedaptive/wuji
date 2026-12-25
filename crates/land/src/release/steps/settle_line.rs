use wuji_api::{GitHistory, GitObjects, GitRefs, GitRemote, LogOps};

use super::{resolve_starts, settle_policy, settle_version, stopped_end, untouched_stores, ReleaseRun, RunEnd, SettledLine};
use crate::release::plan::{
    last_unfinished_plan, policy_changed, AddReleaseRequest, IdSource, LineRole, PinnedNext, PinnedRole, ReleaseError,
    ReleaseOutcome,
};
use crate::release::policy::render_line_name;
use crate::squash::LandRefs;

pub(crate) fn settle_line<G, L>(
    git: &G,
    log: &L,
    refs: &LandRefs,
    request: &AddReleaseRequest,
    run: &mut ReleaseRun,
) -> Result<Result<SettledLine, RunEnd>, ReleaseError>
where
    G: ?Sized + GitRefs + GitHistory + GitRemote + GitObjects,
    L: LogOps,
{
    let (commit, policy) = match settle_policy(git, refs, run, request.policy_at.as_deref()).map_err(ReleaseError::Git)? {
        Ok(settled) => settled,
        Err(outcome) => return Ok(Err(refused(run, outcome))),
    };
    run.remotes = policy.remotes.clone();
    let named = policy.branches.iter().map(|branch| branch.role.as_str()).collect::<Vec<_>>();
    if let Some((role, _)) = request.from_roles.iter().find(|(role, _)| !named.contains(&role.as_str())) {
        return Ok(Err(refused(run, ReleaseOutcome::UnknownRole { role: role.clone() })));
    }
    let (version, base) = match settle_version(git, &policy, &request.ask).map_err(ReleaseError::Git)? {
        Ok(settled) => settled,
        Err(outcome) => return Ok(Err(refused(run, outcome))),
    };
    run.version = Some(version.clone());
    run.roles = policy
        .branches
        .iter()
        .map(|branch| LineRole { role: branch.role.clone(), branch: render_line_name(&branch.name, &version) })
        .collect();
    let (given, defaults) = match resolve_starts(git, request, &policy, &version, base.as_ref()).map_err(ReleaseError::Git)? {
        Ok(starts) => starts,
        Err(outcome) => return Ok(Err(refused(run, outcome))),
    };
    let plan = last_unfinished_plan(&log.read_valued_log().map_err(ReleaseError::Oplog)?, &version);
    if let Some(outcome) = policy_changed(plan.as_ref(), request.policy_at.is_some(), &commit, &run.remotes) {
        let next = plan.map(|plan| {
            let source = IdSource::UnfinishedPlan { at: plan.at };
            let from = plan.starts.into_iter().map(|(role, id)| PinnedRole { role, id, source: source.clone() });
            PinnedNext { version, from: from.collect(), policy_at: plan.policy_commit }
        });
        return Ok(Err(RunEnd { next, ..refused(run, outcome) }));
    }
    Ok(Ok(SettledLine { version, given, defaults, plan }))
}

fn refused(run: &mut ReleaseRun, outcome: ReleaseOutcome) -> RunEnd {
    run.stores = untouched_stores(&run.remotes, None);
    stopped_end(run, outcome, Vec::new())
}
