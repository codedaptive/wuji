use wuji_api::{GitHistory, GitObjects, GitRefs, GitRemote, LogOps};

use super::{
    line_end, open_end, read_line, relate_seen, stopped_end, store_branches, unread_end, write_round, ReleaseRun, RoundEnd,
    RunEnd, SettledLine,
};
use crate::release::plan::{plan_line, settled_starts, LineDecision, LineInput, LineRead, ReleaseError, ReleaseOutcome};

const ROUNDS: u32 = 3;

pub(crate) fn open_line<G, L>(git: &G, log: &L, run: &mut ReleaseRun, line: &SettledLine) -> Result<RunEnd, ReleaseError>
where
    G: ?Sized + GitRefs + GitHistory + GitRemote + GitObjects,
    L: LogOps,
{
    let roles = run.roles.clone();
    let remotes = run.remotes.clone();
    let finishes = line.plan.as_ref().map(|plan| plan.op_id.clone());
    let mut given = line.given.clone();
    run.starts =
        settled_starts(&roles, given.as_deref(), line.plan.as_ref(), line.defaults.as_deref()).unwrap_or_default();
    let mut settled = Vec::new();
    let mut changed: Vec<String> = Vec::new();
    let mut last: Option<LineRead> = None;
    loop {
        let read = match read_line(git, &roles, &remotes) {
            Ok(read) => read,
            Err(failure) => return Ok(unread_end(run, failure.outcome()?, last.as_ref(), &settled)),
        };
        let input = LineInput {
            roles: &roles,
            read: &read,
            given: given.as_deref(),
            defaults: line.defaults.as_deref(),
            plan: line.plan.as_ref(),
        };
        let decision = match plan_line(&input, &mut |reference, found| relate_seen(git, run, reference, found)) {
            Ok(decision) => decision,
            Err(failure) => return Ok(unread_end(run, failure.outcome()?, Some(&read), &settled)),
        };
        let (judged, starts) = match decision {
            LineDecision::Write { judged, starts } if !run.dry_run => (judged, starts),
            decision => return Ok(line_end(run, decision, &read, line, &settled)),
        };
        if run.records == 0 {
            given = Some(starts.iter().map(|start| start.id.clone()).collect());
            run.starts = starts;
        }
        let stale = match write_round(git, log, run, &read, &judged, &mut settled)? {
            RoundEnd::Done => return Ok(open_end(run, &judged, &settled, finishes)),
            RoundEnd::Stop(outcome) => return Ok(stopped_end(run, outcome, store_branches(&judged, &settled, &[]))),
            RoundEnd::Stale(refname) => refname,
        };
        if !changed.contains(&stale) {
            changed.push(stale);
        }
        if run.records == ROUNDS {
            let outcome = ReleaseOutcome::KeptChanging { branches: changed };
            return Ok(stopped_end(run, outcome, store_branches(&judged, &settled, &[])));
        }
        last = Some(read);
    }
}
