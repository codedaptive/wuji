// codechi:test zit
use crate::fixture::{fix, made, without, Fixture, SQUASH_REF, ZONE_REF};
use join_memory::JoinMemory;
use oplog_memory::LogMemory;
use std::path::Path;
use wuji_api::{GitObjects, GitRefs, LogOps};
use wuji_types::{SquashAnswer, SquashPartAnswer};

#[test]
fn without_last_squashes_the_prefix_and_repeat_is_same() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let join = JoinMemory::new(&fx.git);
    let first = fx.commit(&fx.base, "one", "one\n", "one");
    let held = fx.commit(&first, "held", "held\n", "held");
    fx.set_ref(ZONE_REF, &held);
    let part = without(&["held"]);
    let squash = made(fx.part(&log, &join, &part));
    assert_eq!(squash.source, first);
    assert_eq!(squash.requests, vec!["one"]);
    let tree = fx.git.tree_of(&squash.commit).unwrap();
    for (name, expected) in [("base", Some(b"base\n".as_slice())), ("one", Some(b"one\n".as_slice())), ("held", None)] {
        let blob = fx.git.tree_entry(&tree, Path::new(name)).unwrap();
        let bytes = blob.map(|id| fx.git.object_bytes(&[id]).unwrap().remove(0));
        assert_eq!(bytes.as_deref(), expected, "{name}");
    }
    assert_eq!(fx.git.read_ref(ZONE_REF).unwrap(), Some(held.clone()));
    assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), Some(squash.commit.clone()));
    let records = log.read_op_log().unwrap().records;
    assert!(!records.is_empty());
    assert_eq!(fx.part(&log, &join, &part), SquashPartAnswer::Squashed(SquashAnswer::Same(squash)));
    assert_eq!(log.read_op_log().unwrap().records, records);
    assert_eq!(fx.git.read_ref(ZONE_REF).unwrap(), Some(held));
}

#[test]
fn fix_joined_last_keeps_the_change_id_without_moving_the_zone() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let join = JoinMemory::new(&fx.git);
    let first = fx.commit(&fx.base, "one", "one\n", "one");
    fx.set_ref(ZONE_REF, &first);
    let prior = fx.squash(&log, &join);
    let last = fx.commit(&first, "fix", "fix\n", "fix");
    fx.set_ref(ZONE_REF, &last);
    let squash = made(fx.part(&log, &join, &fix("fix")));
    assert_eq!(squash.source, last);
    assert_eq!(squash.requests, vec!["one", "fix"]);
    assert_eq!(squash.change_id, prior.change_id);
    assert_eq!(fx.git.read_ref(ZONE_REF).unwrap(), Some(last));
}

#[test]
fn without_accepts_a_published_squash_and_draws_a_new_change_id() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let join = JoinMemory::new(&fx.git);
    let first = fx.commit(&fx.base, "one", "one\n", "one");
    fx.set_ref(ZONE_REF, &first);
    let prior = fx.squash(&log, &join);
    fx.set_ref("refs/heads/main", &prior.commit);
    let next = fx.commit(&prior.commit, "next", "next\n", "next");
    let held = fx.commit(&next, "held", "held\n", "held");
    fx.set_ref(ZONE_REF, &held);
    let squash = made(fx.part(&log, &join, &without(&["held"])));
    assert_ne!(squash.change_id, prior.change_id);
    assert_eq!(squash.source, next);
    assert_eq!(squash.requests, vec!["next"]);
    assert_eq!(fx.git.read_ref(ZONE_REF).unwrap(), Some(held));
}
