use wuji_types::Oid;

use super::{unread_end, ReleaseRun, SettledCopy};
use crate::release::plan::{
    BranchState, LineRead, LineRole, ReleaseOutcome, ReleaseStore, RunEnding, StoreRead, StoreResult, StoreWrite,
};

fn id(c: char) -> Oid {
    Oid::parse(&c.to_string().repeat(40)).unwrap()
}

fn origin() -> ReleaseStore {
    ReleaseStore::Remote("origin".to_string())
}

fn result(store: ReleaseStore, write: StoreWrite) -> StoreResult {
    StoreResult { store, write, guarded: Vec::new() }
}

#[test]
fn unread_end_is_refused_before_a_write_and_keeps_this_runs_writes_after_one() {
    let outcome = ReleaseOutcome::RemoteUnreachable { remote: "origin".to_string() };
    let read = LineRead {
        stores: vec![
            StoreRead { store: ReleaseStore::Local, ids: vec![None] },
            StoreRead { store: origin(), ids: vec![Some(id('b'))] },
        ],
    };
    let made = SettledCopy {
        store: ReleaseStore::Local,
        branch: "develop-3.3.x".to_string(),
        state: BranchState::Created,
        id: id('a'),
    };
    let written = vec![result(ReleaseStore::Local, StoreWrite::Written)];
    let rows = [
        ("no line read", 0, vec![], None, vec![], RunEnding::Refused,
            [StoreWrite::NotReached, StoreWrite::NotReached], vec![]),
        ("read, nothing written", 0, vec![], Some(&read), vec![], RunEnding::Refused,
            [StoreWrite::NotReached, StoreWrite::NothingToWrite],
            vec![(BranchState::Absent, None), (BranchState::Present, Some(id('b')))]),
        ("after a local write", 1, written, Some(&read), vec![made], RunEnding::Stopped,
            [StoreWrite::Written, StoreWrite::NothingToWrite],
            vec![(BranchState::Created, Some(id('a'))), (BranchState::Present, Some(id('b')))]),
    ];
    for (name, records, stores, last, settled, ending, writes, branches) in rows {
        let mut run = ReleaseRun {
            records,
            stores,
            remotes: vec!["origin".to_string()],
            roles: vec![LineRole { role: "develop".to_string(), branch: "develop-3.3.x".to_string() }],
            ..ReleaseRun::default()
        };
        let end = unread_end(&mut run, outcome.clone(), last, &settled);
        assert_eq!(end.outcome, outcome, "{name}");
        assert_eq!(end.ending, ending, "{name}");
        let [local, remote] = writes;
        assert_eq!(run.stores, vec![result(ReleaseStore::Local, local), result(origin(), remote)], "{name}");
        let got: Vec<_> = end.branches.into_iter().map(|branch| (branch.state, branch.found)).collect();
        assert_eq!(got, branches, "{name}");
    }
}
