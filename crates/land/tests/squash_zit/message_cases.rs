// codechi:test zit
use crate::fixture::{made, refs, Fixture, ACTOR, SQUASH_REF, ZONE};
use join_memory::JoinMemory;
use land::{read_squash, squash_with_commit_hooks_settling};
use oplog_memory::LogMemory;
use std::path::Path;
use wuji_api::{GitObjects, GitRefs, LogOps};
use wuji_types::{Receipts, SquashAnswer};

#[test]
fn squash_with_commit_hooks_settling_preserves_the_caller_message_and_trailers() {
    for (name, message, head, trailer) in [
        ("body", "Fix the guard\n\nWhy it was wrong.\n", "Fix the guard\n\nWhy it was wrong.", ""),
        ("caller trailer", "Fix the guard\n\nWhy it was wrong.\n\nFeature: x\n", "Fix the guard\n\nWhy it was wrong.", "Feature: x\n"),
    ] {
        let fx = Fixture::new();
        let log = LogMemory::new(&fx.git);
        let join = JoinMemory::new(&fx.git);
        let z1 = fx.commit_on(&fx.base, &[("z", "zone\n")], "add z", Some("r2"));
        let z2 = fx.commit_on(&z1, &[("y", "y\n")], "add y", Some("r1"));
        let z3 = fx.commit_on(&z2, &[("x", "x\n")], "add x", Some("r2"));
        fx.set_branch("zone/land", &z3);
        let squash = made(squash_with_commit_hooks_settling(&fx.git, &log, &join, &refs(), ZONE, ACTOR, Some(message), &Receipts(&|_: &Path| false)).unwrap().answer);
        let actual = fx.git.commit_info(&squash.commit).unwrap().message;
        let expected = format!("{head}\n\n- r2: add z; add x\n- r1: add y\n\n{trailer}Wuji-Change-Id: {}\nWuji-Zone: land\nWuji-Squash-Of: {z3}\n", squash.change_id.as_str());
        assert_eq!(actual, expected, "{name}");
        assert_eq!(squash.requests, vec!["r2", "r1"], "{name}");
        assert_eq!(read_squash(&fx.git, &squash.commit).unwrap(), squash, "{name}");
        let before = log.read_op_log().unwrap();
        let repeated = squash_with_commit_hooks_settling(&fx.git, &log, &join, &refs(), ZONE, ACTOR, Some(message), &Receipts(&|_: &Path| false)).unwrap();
        assert_eq!(repeated.answer, SquashAnswer::Same(squash.clone()), "{name}");
        assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), Some(squash.commit), "{name}");
        assert_eq!(log.read_op_log().unwrap(), before, "{name}");
    }
}
