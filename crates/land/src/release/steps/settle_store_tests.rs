use wuji_types::Oid;

use super::{settle_store, SettledCopy};
use crate::release::plan::{BranchState, CopyVerdict, JudgedCopy, JudgedStore, ReleaseStore};

fn id(c: char) -> Oid {
    Oid::parse(&c.to_string().repeat(40)).unwrap()
}

#[test]
fn settle_store_adds_each_absent_copy_in_the_state_its_ref_is_given() {
    let copy = |branch: &str, found: Option<char>, verdict| JudgedCopy {
        role: "r".to_string(),
        branch: branch.to_string(),
        reference: id('a'),
        found: found.map(id),
        verdict,
    };
    let store = JudgedStore {
        store: ReleaseStore::Local,
        copies: vec![
            copy("develop-3.3.x", None, CopyVerdict::Create),
            copy("candidate-3.3.x", Some('a'), CopyVerdict::Present),
            copy("hotfix-3.3.x", None, CopyVerdict::Create),
        ],
    };
    let mut settled = Vec::new();
    settle_store(&store, &mut settled, |refname| match refname {
        "refs/heads/develop-3.3.x" => BranchState::Created,
        _ => BranchState::Present,
    });
    let made = |branch: &str, state| SettledCopy {
        store: ReleaseStore::Local,
        branch: branch.to_string(),
        state,
        id: id('a'),
    };
    assert_eq!(settled, vec![made("develop-3.3.x", BranchState::Created), made("hotfix-3.3.x", BranchState::Present)]);
}
