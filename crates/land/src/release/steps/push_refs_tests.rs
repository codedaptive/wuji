use wuji_types::{Oid, PushLease, PushRef};

use super::push_refs;
use crate::release::plan::{CopyVerdict, JudgedCopy, JudgedStore, ReleaseStore};

fn id(c: char) -> Oid {
    Oid::parse(&c.to_string().repeat(40)).unwrap()
}

fn copy(branch: &str, reference: char, found: Option<char>, verdict: CopyVerdict) -> JudgedCopy {
    JudgedCopy { role: "r".to_string(), branch: branch.to_string(), reference: id(reference), found: found.map(id), verdict }
}

#[test]
fn push_refs_create_the_absent_leased_absent_and_send_each_present_copy_leased_at_its_id() {
    let remote = JudgedStore {
        store: ReleaseStore::Remote("origin".to_string()),
        copies: vec![
            copy("develop-3.3.x", 'a', None, CopyVerdict::Create),
            copy("candidate-3.3.x", 'b', Some('c'), CopyVerdict::Stale),
            copy("hotfix-3.3.x", 'b', Some('b'), CopyVerdict::Present),
        ],
    };
    let want = vec![
        PushRef { refname: "refs/heads/develop-3.3.x".to_string(), new: Some(id('a')), lease: PushLease::Absent },
        PushRef { refname: "refs/heads/candidate-3.3.x".to_string(), new: Some(id('c')), lease: PushLease::At(id('c')) },
        PushRef { refname: "refs/heads/hotfix-3.3.x".to_string(), new: Some(id('b')), lease: PushLease::At(id('b')) },
    ];
    assert_eq!(push_refs(&remote), want);
}
