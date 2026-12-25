use wuji_types::Oid;

use super::{line_end, ReleaseRun, SettledCopy, SettledLine};
use crate::release::plan::{
    BranchState, CopyVerdict, IdSource, JudgedCopy, JudgedStore, LineDecision as D, LineRead, LineRole, PinnedNext,
    PinnedRole, ReleaseOutcome as O, ReleaseStore, RunEnding as E, StoreBranch, StoreRead, UnfinishedPlan,
};
use crate::release::policy::LineVersion;

const ROLES: [&str; 2] = ["develop", "candidate"];

fn id(c: char) -> Oid {
    Oid::parse(&c.to_string().repeat(40)).unwrap()
}

fn v33() -> LineVersion {
    LineVersion { major: 3, minor: 3 }
}

fn pins(a: char, b: char, source: IdSource) -> Vec<PinnedRole> {
    ROLES.iter().zip([a, b]).map(|(role, c)| PinnedRole { role: role.to_string(), id: id(c), source: source.clone() }).collect()
}

fn run(records: u32, starts: Vec<PinnedRole>, dry_run: bool) -> ReleaseRun {
    let roles = ROLES.iter().map(|role| LineRole { role: role.to_string(), branch: format!("{role}-3.3.x") }).collect();
    let (version, policy_commit) = (Some(v33()), Some(id('c')));
    ReleaseRun { dry_run, records, version, policy_commit, roles, starts, ..ReleaseRun::default() }
}

fn read() -> LineRead {
    let origin = ReleaseStore::Remote("origin".to_string());
    let stores = vec![
        StoreRead { store: ReleaseStore::Local, ids: vec![Some(id('a')), None] },
        StoreRead { store: origin, ids: vec![None, None] },
    ];
    LineRead { stores }
}

fn line(plan: bool) -> SettledLine {
    let plan = plan.then(|| UnfinishedPlan {
        op_id: "op-plan".to_string(),
        at: 1700,
        policy_commit: id('9'),
        remotes: vec!["origin".to_string()],
        starts: vec![],
    });
    SettledLine { version: v33(), given: None, defaults: None, plan }
}

fn present() -> Vec<JudgedStore> {
    let copies = ROLES.iter().zip(['a', 'b']).map(|(role, c)| JudgedCopy {
        role: role.to_string(),
        branch: format!("{role}-3.3.x"),
        reference: id(c),
        found: Some(id(c)),
        verdict: CopyVerdict::Present,
    });
    vec![JudgedStore { store: ReleaseStore::Local, copies: copies.collect() }]
}

#[test]
fn line_end_answers_each_decision_that_ends_the_run() {
    let next = |from: Vec<PinnedRole>, at: char| Some(PinnedNext { version: v33(), from, policy_at: id(at) });
    let kept = pins('a', 'b', IdSource::UnfinishedPlan { at: 1700 });
    let adopted = pins('a', 'b', IdSource::LocalCopy);
    let first = pins('a', 'b', IdSource::NewInRun);
    let later = pins('d', 'e', IdSource::NewInRun);
    let record = pins('a', 'b', IdSource::LineRecord);
    let pin = D::PinConflict { branch: "develop-3.3.x".to_string(), pinned: id('a'), found: id('1'), starts: first.clone(), judged: vec![] };
    let local = ReleaseStore::Local;
    let copy = D::CopyConflict { store: local.clone(), branch: "candidate-3.3.x".to_string(), planned: id('b'), found: id('5'), starts: later, judged: vec![] };
    let pin_outcome = O::PinConflict { branch: "develop-3.3.x".to_string(), pinned: id('a'), found: id('1') };
    let copy_outcome = O::CopyConflict { store: local, branch: "candidate-3.3.x".to_string(), planned: id('b'), found: id('5') };
    let rows = [
        ("partly open with a plan pins this run's commit", run(0, vec![], false), D::PartlyOpen { pinned: kept.clone(), judged: vec![] }, true,
            (O::LinePartlyOpen, E::Refused, next(kept.clone(), 'c'), kept)),
        ("partly open with no plan pins this run's commit", run(0, vec![], false), D::PartlyOpen { pinned: adopted.clone(), judged: vec![] }, false,
            (O::LinePartlyOpen, E::Refused, next(adopted.clone(), 'c'), adopted)),
        ("no tag has no next", run(0, vec![], false), D::NoTag, false, (O::NoTagForVersion { version: v33() }, E::Refused, None, vec![])),
        ("a first-read pin conflict pins its starts", run(0, vec![], false), pin, false,
            (pin_outcome, E::Refused, next(first.clone(), 'c'), first.clone())),
        ("a later copy conflict keeps the first round's starts", run(1, first.clone(), false), copy, false,
            (copy_outcome, E::Stopped, next(first.clone(), 'c'), first.clone())),
        ("already open on the first read finishes the plan", run(0, vec![], false),
            D::AlreadyOpen { judged: present(), starts: record.clone(), finishes: Some("op-plan".to_string()) }, true,
            (O::AlreadyOpen, E::AlreadyOpen, None, record)),
        ("a dry run's write is a dry run", run(0, vec![], true), D::Write { judged: present(), starts: first.clone() }, false,
            (O::DryRun, E::DryRun, None, first)),
    ];
    let failures: Vec<String> = rows
        .into_iter()
        .filter_map(|(name, mut run, decision, plan, want)| {
            let end = line_end(&mut run, decision, &read(), &line(plan), &[]);
            let got = (end.outcome, end.ending, end.next, run.starts);
            (got != want).then(|| format!("{name}: got {got:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn line_end_lists_the_judged_copies_with_this_runs_writes() {
    let origin = ReleaseStore::Remote("origin".to_string());
    let made = SettledCopy { store: origin.clone(), branch: "develop-3.3.x".to_string(), state: BranchState::Created, id: id('a') };
    let copy = |role: &str, reference: char, found: Option<char>, verdict| JudgedCopy {
        role: role.to_string(),
        branch: format!("{role}-3.3.x"),
        reference: id(reference),
        found: found.map(id),
        verdict,
    };
    let judged = vec![
        JudgedStore {
            store: ReleaseStore::Local,
            copies: vec![copy("develop", 'a', Some('1'), CopyVerdict::Stale), copy("candidate", 'b', Some('5'), CopyVerdict::Divergent)],
        },
        JudgedStore {
            store: origin.clone(),
            copies: vec![copy("develop", 'a', None, CopyVerdict::Create), copy("candidate", 'b', Some('b'), CopyVerdict::Present)],
        },
    ];
    let branch = |store: &ReleaseStore, role: &str, state, found: Option<char>| StoreBranch {
        store: store.clone(),
        role: role.to_string(),
        branch: format!("{role}-3.3.x"),
        state,
        found: found.map(id),
    };
    let want = vec![
        branch(&ReleaseStore::Local, "develop", BranchState::Stale, Some('1')),
        branch(&ReleaseStore::Local, "candidate", BranchState::Divergent, Some('5')),
        branch(&origin, "develop", BranchState::Created, Some('a')),
        branch(&origin, "candidate", BranchState::Present, Some('b')),
    ];
    let rows = [
        ("partly open", D::PartlyOpen { pinned: pins('a', 'b', IdSource::LocalCopy), judged: judged.clone() }),
        ("pin conflict", D::PinConflict { branch: "develop-3.3.x".to_string(), pinned: id('a'), found: id('7'), starts: vec![], judged: judged.clone() }),
        ("copy conflict", D::CopyConflict { store: ReleaseStore::Local, branch: "candidate-3.3.x".to_string(), planned: id('b'), found: id('5'), starts: vec![], judged }),
    ];
    let failures: Vec<String> = rows
        .into_iter()
        .filter_map(|(name, decision)| {
            let mut run = run(1, pins('a', 'b', IdSource::NewInRun), false);
            let got = line_end(&mut run, decision, &read(), &line(false), &[made.clone()]).branches;
            (got != want).then(|| format!("{name}: got {got:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
