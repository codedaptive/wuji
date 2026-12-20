// codechi:test zit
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
use join::{BaseJoinAnswer, JoinAnswer, Receipts, RequestBase};
use std::path::Path;
use support::{Fixture, ACTOR, REQUEST_REF, ZONE, ZONE_REF};

fn scenario() -> (Fixture, Oid, Oid, Oid, Oid, Oid) {
    let f = Fixture::new();
    let root = f.commit(&[("shared", b"root\n")], None, "root\n");
    let z0 = f.commit(&[("shared", b"root\n"), ("zone0", b"z0\n")], Some(&root), "z0\n");
    let d1 = f.commit(&[("shared", b"root\n"), ("dev1", b"d1\n")], Some(&root), "d1\n");
    let d2 = f.commit(&[("shared", b"root\n"), ("dev1", b"d1\n"), ("dev2", b"d2\n")], Some(&d1), "d2\n");
    let c1 = f.commit(&[("shared", b"root\n"), ("dev1", b"d1\n"), ("dev2", b"d2\n"), ("own1", b"c1\n")], Some(&d2), "c1\n");
    let c2 = f.commit(&[("shared", b"root\n"), ("dev1", b"d1\n"), ("dev2", b"d2\n"), ("own1", b"c1\n"), ("own2", b"c2\n")], Some(&c1), "c2\n");
    let z1 = f.commit(&[("shared", b"root\n"), ("zone0", b"z0\n"), ("zone1", b"z1\n")], Some(&z0), "z1\n");
    f.checkout(&z1, &c2);
    (f, root, z0, d2, c2, z1)
}

#[test]
fn replay_range_start_with_origin_excludes_develop() {
    let (f, root, z0, develop, request, zone) = scenario();
    for (origin, expected) in [(Some(&develop), &develop), (None, &root)] {
        assert_eq!(
            join::replay_range_start_with_origin(&f.git, &zone, origin, &request, Some(&z0)).unwrap(),
            Some(expected.clone()),
            "origin {origin:?}",
        );
    }
}

#[test]
fn join_on_base_with_origin_settling_replays_only_request_commits() {
    let (f, _root, z0, develop, _request, zone) = scenario();
    let base = RequestBase { base: z0, partners: vec![] };
    let answer = f.caller(|| {
        join::join_on_base_with_origin_settling(
            &f.git, &f.repo.path, ZONE, REQUEST_REF, &base, Some(&develop), &[], ACTOR,
            &Receipts(&|_: &Path| false),
        ).map(|s| s.answer.answer)
    });
    let BaseJoinAnswer::Plain(JoinAnswer::Rebased { to, .. }) = answer else {
        panic!("expected Plain(Rebased), got {answer:?}");
    };
    assert_eq!(f.git.read_ref(ZONE_REF).unwrap(), Some(zone.clone()));
    let range = format!("{}..{}", zone.as_str(), to.as_str());
    assert_eq!(f.run(&["rev-list", "--count", &range], None, false).trim(), "2");
    assert_eq!(f.run(&["log", "--reverse", "--format=%s", &range], None, false), "c1\nc2\n");
    let expected = f.tree(&[
        ("shared", b"root\n"), ("zone0", b"z0\n"), ("zone1", b"z1\n"),
        ("own1", b"c1\n"), ("own2", b"c2\n"),
    ]);
    assert_eq!(f.git.commit_info(&to).unwrap().tree, expected);
}
