use wuji_types::Oid;

use super::{open_end, ReleaseRun, RunEnd, SettledCopy};
use crate::release::plan::{
    BranchState, CopyVerdict, JudgedCopy, JudgedStore, ReleaseOutcome, ReleaseStore, RunEnding, StoreBranch,
};

fn id(c: char) -> Oid {
    Oid::parse(&c.to_string().repeat(40)).unwrap()
}

fn judged(found: Option<char>, verdict: CopyVerdict) -> Vec<JudgedStore> {
    let copy = JudgedCopy {
        role: "develop".to_string(),
        branch: "develop-3.3.x".to_string(),
        reference: id('a'),
        found: found.map(id),
        verdict,
    };
    vec![JudgedStore { store: ReleaseStore::Local, copies: vec![copy] }]
}

fn branches(state: BranchState, found: Option<char>) -> Vec<StoreBranch> {
    let branch = "develop-3.3.x".to_string();
    vec![StoreBranch { store: ReleaseStore::Local, role: "develop".to_string(), branch, state, found: found.map(id) }]
}

#[test]
fn open_end_is_opened_when_a_branch_was_made_and_already_open_otherwise() {
    let created = vec![SettledCopy {
        store: ReleaseStore::Local,
        branch: "develop-3.3.x".to_string(),
        state: BranchState::Created,
        id: id('a'),
    }];
    let end = |outcome, ending, finishes: Option<&str>, branches| RunEnd {
        outcome,
        ending,
        finishes: finishes.map(str::to_string),
        branches,
        next: None,
    };
    let rows = [
        (
            "a dry run",
            true,
            judged(None, CopyVerdict::Create),
            vec![],
            end(ReleaseOutcome::DryRun, RunEnding::DryRun, None, branches(BranchState::Absent, None)),
        ),
        (
            "a branch made opens the line",
            false,
            judged(None, CopyVerdict::Create),
            created,
            end(ReleaseOutcome::Opened, RunEnding::Opened, None, branches(BranchState::Created, Some('a'))),
        ),
        (
            "nothing made is already open and finishes the plan",
            false,
            judged(Some('a'), CopyVerdict::Present),
            vec![],
            end(ReleaseOutcome::AlreadyOpen, RunEnding::AlreadyOpen, Some("op-plan"), branches(BranchState::Present, Some('a'))),
        ),
    ];
    for (name, dry_run, judged, settled, want) in rows {
        let run = ReleaseRun { dry_run, ..ReleaseRun::default() };
        assert_eq!(open_end(&run, &judged, &settled, Some("op-plan".to_string())), want, "{name}");
    }
}
