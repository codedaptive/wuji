use wuji_types::Oid;

use super::{read_branches, SettledCopy};
use crate::release::plan::{BranchState, LineRead, LineRole, ReleaseStore, StoreBranch, StoreRead};

fn id(c: char) -> Oid {
    Oid::parse(&c.to_string().repeat(40)).unwrap()
}

fn branch(store: ReleaseStore, role: &str, state: BranchState, found: Option<char>) -> StoreBranch {
    StoreBranch { store, role: role.to_string(), branch: format!("{role}-3.3.x"), state, found: found.map(id) }
}

#[test]
fn read_branches_states_each_read_copy_after_the_run() {
    let origin = ReleaseStore::Remote("origin".to_string());
    let roles: Vec<LineRole> = ["develop", "candidate"]
        .iter()
        .map(|role| LineRole { role: role.to_string(), branch: format!("{role}-3.3.x") })
        .collect();
    let read = LineRead {
        stores: vec![
            StoreRead { store: ReleaseStore::Local, ids: vec![Some(id('a')), None] },
            StoreRead { store: origin.clone(), ids: vec![None, Some(id('b'))] },
        ],
    };
    let settled = [SettledCopy { store: origin.clone(), branch: "develop-3.3.x".to_string(), state: BranchState::Created, id: id('a') }];
    let want = vec![
        branch(ReleaseStore::Local, "develop", BranchState::Present, Some('a')),
        branch(ReleaseStore::Local, "candidate", BranchState::Absent, None),
        branch(origin.clone(), "develop", BranchState::Created, Some('a')),
        branch(origin, "candidate", BranchState::Present, Some('b')),
    ];
    assert_eq!(read_branches(&roles, &read, &settled), want);
}
