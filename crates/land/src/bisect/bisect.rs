use std::time::Duration;

use gitio::{Git, Oid};
use oplog::{read_wuji_trailers, WujiTrailerError};
use wuji_api::Runner;

use crate::LandRefs;

use super::probe_commit::probe_commit;
use super::{
    culprit_of_landing, decide_bisect_range, on_first_parent_line, search_first_failing, BisectAnswer, BisectError,
    BisectReport, BisectVerdict, Culprit, ProbeOutcome, TestCommand,
};

pub fn bisect(
    git: &Git,
    runner: &dyn Runner,
    refs: &LandRefs,
    last_pass: &Oid,
    failed: &Oid,
    test_command: &TestCommand,
    timeout: Duration,
) -> Result<BisectReport, BisectError> {
    let origin_ref = format!("refs/heads/{}", refs.origin_branch);
    let tip = git
        .read_ref(&origin_ref)
        .map_err(BisectError::Git)?
        .ok_or(BisectError::OriginMissing { refname: origin_ref })?;
    let candidates = decide_bisect_range(refs, &tip, last_pass, failed, |base, tip| first_parent_line(git, base, tip))?;
    let mut probes = Vec::new();
    let verdict = search_first_failing(last_pass, &candidates, |commit| {
        let probe = probe_commit(git, runner, commit, test_command, timeout)?;
        let passed = probe.outcome == ProbeOutcome::Passed;
        probes.push(probe);
        Ok(passed)
    })?;
    let answer = match verdict {
        BisectVerdict::FirstFailing(commit) => BisectAnswer::Culprit(culprit_at(git, &commit)?),
        BisectVerdict::NotFound(why) => BisectAnswer::NotFound(why),
    };
    Ok(BisectReport { answer, probes })
}

/// `tip`'s first-parent commits that `base` cannot reach, oldest first, when `base` is on that line; else None.
fn first_parent_line(git: &Git, base: &Oid, tip: &Oid) -> Result<Option<Vec<Oid>>, BisectError> {
    let line = git.first_parent_list(base, tip).map_err(BisectError::Git)?;
    let oldest_first_parent = match line.first() {
        Some(oldest) => git.commit_info(oldest).map_err(BisectError::Git)?.parents.into_iter().next(),
        None => None,
    };
    Ok(on_first_parent_line(base, tip, &line, oldest_first_parent.as_ref()).then_some(line))
}

/// The Culprit for landing `commit`, read from its squash's Wuji trailers.
fn culprit_at(git: &Git, commit: &Oid) -> Result<Culprit, BisectError> {
    let parents = git.commit_info(commit).map_err(BisectError::Git)?.parents;
    culprit_of_landing(commit, &parents, |squash| {
        read_wuji_trailers(git, &git.commit_info(squash).map_err(WujiTrailerError::Git)?.message)
    })
    .map_err(BisectError::Culprit)
}
