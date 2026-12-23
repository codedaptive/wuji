// codechi:test zit
#[allow(dead_code)]
#[path = "../partner_base/support.rs"]
mod support;
#[path = "../partner_base/commit_tree.rs"]
mod commit_tree;
#[path = "../partner_base/author_name.rs"]
mod author_name;
#[path = "../partner_base/author_email.rs"]
mod author_email;
#[path = "../partner_base/author_date.rs"]
mod author_date;

use join::{BaseJoinAnswer, JoinAnswer, RequestBase};
use oplog_memory::LogMemory;
use support::{Fixture, Log, REQUEST_REF, ZONE_REF};
use wuji_api::{GitHistory, GitObjects, GitRefs};
use wuji_types::Oid;

fn check_rebased(f: &Fixture, log: &Log<'_>, base: &Oid, zone: &Oid, count: usize, messages: &str, tree: &Oid) {
    let answer = f.join(log, &RequestBase { base: base.clone(), partners: vec![] });
    let BaseJoinAnswer::Plain(JoinAnswer::Rebased { to, .. }) = answer else {
        panic!("expected Plain(Rebased), got {answer:?}");
    };
    assert_eq!(f.git.read_ref(ZONE_REF).unwrap(), Some(zone.clone()));
    assert_eq!(f.git.read_ref(REQUEST_REF).unwrap(), Some(to.clone()));
    assert_eq!(f.git.rev_list(zone, &to).unwrap().len(), count);
    let replayed: String = f.git.first_parent_list(zone, &to).unwrap().iter()
        .map(|id| f.git.commit_info(id).unwrap().message).collect();
    assert_eq!(replayed, messages);
    assert_eq!(f.git.commit_info(&to).unwrap().tree, *tree);
    let mut current = to;
    while current != *zone {
        let info = f.git.commit_info(&current).unwrap();
        assert_eq!(info.parents.len(), 1);
        let parent = info.parents[0].clone();
        assert_ne!(info.tree, f.git.commit_info(&parent).unwrap().tree, "replayed commit must not be empty");
        current = parent;
    }
}

#[test]
fn published_zone_commits_below_record_base_are_not_replayed() {
    let f = Fixture::new();
    let log = LogMemory::new(&f.git);
    let root = f.commit(&[("shared", b"root\n")], None, "root\n");
    let base = f.commit(&[("shared", b"z1\n")], Some(&root), "z1\n");
    let c1 = f.commit(&[("shared", b"z1\n"), ("one", b"1\n")], Some(&base), "c1\n");
    let c2 = f.commit(&[("shared", b"z1\n"), ("one", b"1\n"), ("two", b"2\n")], Some(&c1), "c2\n");
    f.place(&base, &c2);
    let origin = f.commit(&[("shared", b"z1\n")], Some(&root), "squash\n");
    let zone = f.commit(&[("shared", b"z2\n")], Some(&origin), "z2\n");
    f.update(ZONE_REF, &zone);
    let expected = f.tree(&[("shared", b"z2\n"), ("one", b"1\n"), ("two", b"2\n")]);
    check_rebased(&f, &log, &base, &zone, 2, "c1\nc2\n", &expected);
}

#[test]
fn fast_forwarded_request_commits_are_not_replayed_twice() {
    let f = Fixture::new();
    let log = LogMemory::new(&f.git);
    let base = f.commit(&[("shared", b"base\n")], None, "base\n");
    let c1 = f.commit(&[("shared", b"base\n"), ("one", b"1\n")], Some(&base), "c1\n");
    f.place(&base, &c1);
    let answer = f.join(&log, &RequestBase { base: base.clone(), partners: vec![] });
    assert!(matches!(answer, BaseJoinAnswer::Plain(JoinAnswer::FastForwarded { .. })), "{answer:?}");
    assert_eq!(f.git.read_ref(ZONE_REF).unwrap(), Some(c1.clone()));
    let c2 = f.commit(&[("shared", b"base\n"), ("one", b"1\n"), ("two", b"2\n")], Some(&c1), "c2\n");
    let zone = f.commit(&[("shared", b"base\n"), ("one", b"zone one\n"), ("zone", b"z\n")], Some(&c1), "z\n");
    f.place(&zone, &c2);
    let expected = f.tree(&[("shared", b"base\n"), ("one", b"zone one\n"), ("two", b"2\n"), ("zone", b"z\n")]);
    check_rebased(&f, &log, &base, &zone, 1, "c2\n", &expected);
}

#[test]
fn unrelated_record_base_falls_back_to_merge_base() {
    let f = Fixture::new();
    let log = LogMemory::new(&f.git);
    let root = f.commit(&[("shared", b"base\n")], None, "root\n");
    let side = f.commit(&[("side", b"side\n")], None, "side\n");
    let request = f.commit(&[("shared", b"base\n"), ("own", b"own\n")], Some(&root), "own\n");
    let zone = f.commit(&[("shared", b"base\n"), ("zone", b"z\n")], Some(&root), "zone\n");
    f.place(&zone, &request);
    let expected = f.tree(&[("shared", b"base\n"), ("own", b"own\n"), ("zone", b"z\n")]);
    check_rebased(&f, &log, &side, &zone, 1, "own\n", &expected);
}
