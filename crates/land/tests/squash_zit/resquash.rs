// codechi:test zit
use crate::fixture::{made, refs, Fixture, ACTOR, SQUASH_REF, ZONE};
use join_memory::JoinMemory;
use land::squash_with_commit_hooks_settling;
use oplog_memory::LogMemory;
use std::path::Path;
use wuji_api::{GitObjects, GitRefs, LogOps};
use wuji_types::{Receipts, SquashAnswer};

#[test]
fn squash_with_commit_hooks_settling_reuses_or_renews_the_change_id() {
    for name in ["changed zone", "repeat", "landed prior", "changed message"] {
        let fx = Fixture::new();
        let log = LogMemory::new(&fx.git);
        let join = JoinMemory::new(&fx.git);
        let z1 = fx.commit_on(&fx.base, &[("z", "zone\n")], "add z", Some("r1"));
        fx.set_branch("zone/land", &z1);
        let first_tree = fx.git.tree_of(&z1).unwrap();
        let first = made(squash_with_commit_hooks_settling(&fx.git, &log, &join, &refs(), ZONE, ACTOR, None, &Receipts(&|_: &Path| false)).unwrap().answer);
        let before = log.read_op_log().unwrap();
        if name == "landed prior" { fx.set_branch("main", &first.commit); }
        let source = if name == "changed zone" || name == "landed prior" {
            let next = fx.commit_on(&z1, &[("y", "more\n")], "add y", Some("r2"));
            fx.set_branch("zone/land", &next);
            next
        } else { z1 };
        let message = (name == "changed message").then_some("Relabel the squash");
        let answer = squash_with_commit_hooks_settling(&fx.git, &log, &join, &refs(), ZONE, ACTOR, message, &Receipts(&|_: &Path| false)).unwrap().answer;
        if name == "repeat" {
            assert_eq!(answer, SquashAnswer::Same(first.clone()), "{name}");
            assert_eq!(log.read_op_log().unwrap(), before, "{name}");
            assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), Some(first.commit), "{name}");
        } else {
            let next = made(answer);
            assert_ne!(next.commit, first.commit, "{name}");
            assert_eq!(next.source, source, "{name}");
            assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), Some(next.commit.clone()), "{name}");
            if name == "landed prior" {
                assert_ne!(next.change_id, first.change_id, "{name}");
                assert_eq!(fx.git.commit_info(&next.commit).unwrap().parents, vec![first.commit], "{name}");
            } else {
                assert_eq!(next.change_id, first.change_id, "{name}");
                if name == "changed message" {
                    let info = fx.git.commit_info(&next.commit).unwrap();
                    assert_eq!(info.tree, first_tree, "{name}");
                    assert_eq!(info.parents, vec![fx.base.clone()], "{name}");
                    assert_eq!(info.message.lines().next(), Some("Relabel the squash"), "{name}");
                }
            }
        }
    }
}
