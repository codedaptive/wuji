use wuji_types::{Oid, RefMove};

use super::local_moves;
use crate::release::plan::{CopyVerdict, JudgedCopy, JudgedStore, ReleaseStore};

fn id(c: char) -> Oid {
    Oid::parse(&c.to_string().repeat(40)).unwrap()
}

fn copy(branch: &str, reference: char, found: Option<char>, verdict: CopyVerdict) -> JudgedCopy {
    JudgedCopy { role: "r".to_string(), branch: branch.to_string(), reference: id(reference), found: found.map(id), verdict }
}

#[test]
fn local_moves_create_the_absent_and_guard_each_present_copy_at_its_id() {
    let local = JudgedStore {
        store: ReleaseStore::Local,
        copies: vec![
            copy("develop-3.3.x", 'a', None, CopyVerdict::Create),
            copy("candidate-3.3.x", 'b', Some('c'), CopyVerdict::Stale),
            copy("hotfix-3.3.x", 'b', Some('d'), CopyVerdict::Divergent),
            copy("review-3.3.x", 'e', Some('e'), CopyVerdict::Present),
        ],
    };
    let want = vec![
        RefMove { refname: "refs/heads/develop-3.3.x".to_string(), old: None, new: id('a') },
        RefMove { refname: "refs/heads/candidate-3.3.x".to_string(), old: Some(id('c')), new: id('c') },
        RefMove { refname: "refs/heads/hotfix-3.3.x".to_string(), old: Some(id('d')), new: id('d') },
        RefMove { refname: "refs/heads/review-3.3.x".to_string(), old: Some(id('e')), new: id('e') },
    ];
    assert_eq!(local_moves(&local), want);
}
