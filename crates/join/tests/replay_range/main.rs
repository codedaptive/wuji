// codechi:test rit
//! Replay ranges through join's public interface in throwaway repositories.
#[path = "../common/mod.rs"]
mod common;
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

use gitio::Oid;
use join::{BaseJoinAnswer, JoinAnswer, RequestBase};
use support::{Fixture, REQUEST_REF, ZONE_REF};

fn check_rebased(f: &Fixture, base: &Oid, zone: &Oid, count: &str, messages: &str, tree: &Oid) {
    let answer = f.join(&RequestBase { base: base.clone(), partners: vec![] });
    let BaseJoinAnswer::Plain(JoinAnswer::Rebased { to, .. }) = answer else {
        panic!("expected Plain(Rebased), got {answer:?}");
    };
    assert_eq!(f.git.read_ref(ZONE_REF).unwrap(), Some(zone.clone()));
    assert_eq!(f.git.read_ref(REQUEST_REF).unwrap(), Some(to.clone()));
    let range = format!("{}..{}", zone.as_str(), to.as_str());
    assert_eq!(f.run(&["rev-list", "--count", &range], None, false).trim(), count);
    assert_eq!(f.run(&["log", "--first-parent", "--reverse", "--format=%s", &range], None, false), messages);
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
    let root = f.commit(&[("shared", b"root\n")], None, "root\n");
    let base = f.commit(&[("shared", b"z1\n")], Some(&root), "z1\n");
    let c1 = f.commit(&[("shared", b"z1\n"), ("one", b"1\n")], Some(&base), "c1\n");
    let c2 = f.commit(&[("shared", b"z1\n"), ("one", b"1\n"), ("two", b"2\n")], Some(&c1), "c2\n");
    f.checkout(&base, &c2);
    let origin = f.commit_tree(&f.tree(&[("shared", b"z1\n")]), &[root], "squash\n", &[
        ("GIT_COMMITTER_NAME", "Committer"), ("GIT_COMMITTER_EMAIL", "committer@example.invalid"),
        ("GIT_COMMITTER_DATE", "1700000999 +0000"),
    ]);
    let zone = f.commit(&[("shared", b"z2\n")], Some(&origin), "z2\n");
    f.update(ZONE_REF, &zone);
    let expected = f.tree(&[("shared", b"z2\n"), ("one", b"1\n"), ("two", b"2\n")]);
    check_rebased(&f, &base, &zone, "2", "c1\nc2\n", &expected);
}

#[test]
fn fast_forwarded_request_commits_are_not_replayed_twice() {
    let f = Fixture::new();
    let base = f.commit(&[("shared", b"base\n")], None, "base\n");
    let c1 = f.commit(&[("shared", b"base\n"), ("one", b"1\n")], Some(&base), "c1\n");
    f.checkout(&base, &c1);
    let answer = f.join(&RequestBase { base: base.clone(), partners: vec![] });
    assert!(matches!(answer, BaseJoinAnswer::Plain(JoinAnswer::FastForwarded { .. })), "{answer:?}");
    assert_eq!(f.git.read_ref(ZONE_REF).unwrap(), Some(c1.clone()));
    let c2 = f.commit(&[("shared", b"base\n"), ("one", b"1\n"), ("two", b"2\n")], Some(&c1), "c2\n");
    let zone = f.commit(&[("shared", b"base\n"), ("one", b"zone one\n"), ("zone", b"z\n")], Some(&c1), "z\n");
    f.checkout(&zone, &c2);
    let expected = f.tree(&[("shared", b"base\n"), ("one", b"zone one\n"), ("two", b"2\n"), ("zone", b"z\n")]);
    check_rebased(&f, &base, &zone, "1", "c2\n", &expected);
}

#[test]
fn unrelated_record_base_falls_back_to_merge_base() {
    let f = Fixture::new();
    let root = f.commit(&[("shared", b"base\n")], None, "root\n");
    let side = f.commit(&[("side", b"side\n")], None, "side\n");
    let request = f.commit(&[("shared", b"base\n"), ("own", b"own\n")], Some(&root), "own\n");
    let zone = f.commit(&[("shared", b"base\n"), ("zone", b"z\n")], Some(&root), "zone\n");
    f.checkout(&zone, &request);
    let expected = f.tree(&[("shared", b"base\n"), ("own", b"own\n"), ("zone", b"z\n")]);
    check_rebased(&f, &side, &zone, "1", "own\n", &expected);
}
