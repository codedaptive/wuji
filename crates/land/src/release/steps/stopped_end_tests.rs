use wuji_types::Oid;

use super::{stopped_end, ReleaseRun, RunEnd};
use crate::release::plan::{
    BranchState, IdSource, PinnedNext, PinnedRole, ReleaseOutcome, ReleaseStore, RunEnding, StoreBranch,
};
use crate::release::policy::LineVersion;

fn id(c: char) -> Oid {
    Oid::parse(&c.to_string().repeat(40)).unwrap()
}

fn starts() -> Vec<PinnedRole> {
    vec![PinnedRole { role: "develop".to_string(), id: id('a'), source: IdSource::NewInRun }]
}

fn run(dry_run: bool, records: u32, starts: Vec<PinnedRole>) -> ReleaseRun {
    let version = Some(LineVersion { major: 3, minor: 3 });
    ReleaseRun { dry_run, records, version, policy_commit: Some(id('c')), starts, ..ReleaseRun::default() }
}

#[test]
fn stopped_end_is_refused_before_a_write_stopped_after_one_and_names_the_pinned_next() {
    let next = Some(PinnedNext { version: LineVersion { major: 3, minor: 3 }, from: starts(), policy_at: id('c') });
    let branches = vec![StoreBranch {
        store: ReleaseStore::Local,
        role: "develop".to_string(),
        branch: "develop-3.3.x".to_string(),
        state: BranchState::Present,
        found: Some(id('a')),
    }];
    let rows = [
        ("refused before any write", run(false, 0, starts()), RunEnding::Refused, next.clone()),
        ("stopped after a write", run(false, 1, starts()), RunEnding::Stopped, next.clone()),
        ("a dry run", run(true, 0, starts()), RunEnding::DryRun, next),
        ("no start settled gives no next", run(false, 0, vec![]), RunEnding::Refused, None),
    ];
    for (name, run, ending, next) in rows {
        let outcome = ReleaseOutcome::LinePartlyOpen;
        let want = RunEnd { outcome: outcome.clone(), ending, finishes: None, branches: branches.clone(), next };
        assert_eq!(stopped_end(&run, outcome, branches.clone()), want, "{name}");
    }
}
