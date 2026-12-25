use wuji_types::Oid;

use super::{store_branches, SettledCopy};
use crate::release::plan::{BranchState, CopyVerdict, JudgedCopy, JudgedStore, ReleaseStore, StoreBranch};

fn id(c: char) -> Oid {
    Oid::parse(&c.to_string().repeat(40)).unwrap()
}

fn remote(name: &str) -> ReleaseStore {
    ReleaseStore::Remote(name.to_string())
}

fn store(store: ReleaseStore, copies: [(char, Option<char>, CopyVerdict); 2]) -> JudgedStore {
    let roles = [("develop", "develop-3.3.x"), ("candidate", "candidate-3.3.x")];
    let copies = roles.iter().zip(copies).map(|((role, branch), (reference, found, verdict))| JudgedCopy {
        role: role.to_string(),
        branch: branch.to_string(),
        reference: id(reference),
        found: found.map(id),
        verdict,
    });
    JudgedStore { store, copies: copies.collect() }
}

fn branch(store: ReleaseStore, role: &str, state: BranchState, found: Option<char>) -> StoreBranch {
    StoreBranch { store, role: role.to_string(), branch: format!("{role}-3.3.x"), state, found: found.map(id) }
}

#[test]
fn store_branches_states_each_copy_after_the_run() {
    let judged = [
        store(ReleaseStore::Local, [('a', None, CopyVerdict::Create), ('b', Some('c'), CopyVerdict::Stale)]),
        store(remote("origin"), [('e', Some('e'), CopyVerdict::Present), ('b', None, CopyVerdict::Create)]),
        store(remote("backup"), [('e', Some('d'), CopyVerdict::Divergent), ('b', None, CopyVerdict::Create)]),
    ];
    let settled = [
        SettledCopy { store: ReleaseStore::Local, branch: "develop-3.3.x".to_string(), state: BranchState::Created, id: id('a') },
        SettledCopy { store: remote("origin"), branch: "candidate-3.3.x".to_string(), state: BranchState::Present, id: id('b') },
    ];
    let want = vec![
        branch(ReleaseStore::Local, "develop", BranchState::Created, Some('a')),
        branch(ReleaseStore::Local, "candidate", BranchState::Stale, Some('c')),
        branch(remote("origin"), "develop", BranchState::Unknown, Some('e')),
        branch(remote("origin"), "candidate", BranchState::Present, Some('b')),
        branch(remote("backup"), "develop", BranchState::Divergent, Some('d')),
        branch(remote("backup"), "candidate", BranchState::Absent, None),
    ];
    assert_eq!(store_branches(&judged, &settled, &[id('e')]), want);
}
