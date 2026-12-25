// codechi:test rit
use super::squash_world::{oid, refs, Fixture, ACTOR};
use super::support::{commit, git_oid, require_evidence_done, REQUIRE_NONE};
use crate::bisect_backup::fixture::NO_RECEIPTS;
use crate::support::with_land_log;
use gitio::Git;
use join::Join;
use land::{land_batch_checked_settling, land_batch_checked_with_resolution};
use wuji_api::GitObjects;
use wuji_system::System;
use wuji_types::{BatchLandAnswer, ChangeId, LandError, Oid, Squash};

const ID_A: &str = "klmnopqrstuvwxyzklmnopqrstuvwxyz";

struct World {
    fx: Fixture,
    git: Git,
    base: Oid,
}

impl World {
    fn new() -> Self {
        let fx = Fixture::new();
        fx.git(&["config", "commit.gpgsign", "false"]);
        let base = commit(fx.path(), &tree(&fx, &[("a.txt", "base\n")]), &[], "base\n");
        let world = World { git: fx.land_git(), fx, base };
        world.set_origin(&world.base);
        world
    }

    fn set_origin(&self, tip: &Oid) {
        self.fx.set_branch("main", tip.as_str());
        self.fx.set_branch("integration", tip.as_str());
    }

    fn move_origin(&self, files: &[(&str, &str)]) -> Oid {
        let moved = commit(self.fx.path(), &tree(&self.fx, files), std::slice::from_ref(&self.base), "origin moved\n");
        self.set_origin(&moved);
        moved
    }

    fn squash(&self, files: &[(&str, &str)]) -> Squash {
        let message = format!("land: squash of r1\n\nWuji-Change-Id: {ID_A}\nWuji-Zone: land\nWuji-Request: r1\n");
        Squash {
            commit: commit(self.fx.path(), &tree(&self.fx, files), std::slice::from_ref(&self.base), &message),
            change_id: ChangeId::parse(ID_A).unwrap(),
            source: self.base.clone(),
            requests: vec!["r1".to_string()],
        }
    }

    fn integration(&self) -> Oid {
        oid(&self.fx.ref_of("refs/heads/integration").unwrap())
    }
}

fn tree(fx: &Fixture, files: &[(&str, &str)]) -> Oid {
    let listing: String = files
        .iter()
        .map(|(name, content)| {
            let blob = git_oid(fx.path(), &["hash-object", "-w", "--stdin"], Some(content.as_bytes()));
            format!("100644 blob {blob}\t{name}\n")
        })
        .collect();
    git_oid(fx.path(), &["mktree"], Some(listing.as_bytes()))
}

#[test]
fn a_landing_merge_runs_no_hooks() {
    let world = World::new();
    let origin = world.move_origin(&[("a.txt", "base\n"), ("o.txt", "origin\n")]);
    let squash = world.squash(&[("a.txt", "base\n"), ("s.txt", "squash\n")]);
    for name in ["pre-commit", "commit-msg"] {
        world.fx.install_hook(name, "#!/bin/sh\nexit 7\n");
    }

    let git = &world.git;
    let answer = with_land_log(git, |log| {
        let join = Join::new(git, log, &System);
        land_batch_checked_settling(git, log, &join, &System, &refs(), &squash, ACTOR, Some(&REQUIRE_NONE), &NO_RECEIPTS)
    });
    let BatchLandAnswer::Landed { integration } = answer.map(require_evidence_done).unwrap() else {
        panic!("a clean merge landing must answer Landed");
    };
    let info = git.commit_info(&integration).unwrap();
    assert_eq!(info.parents, vec![origin, squash.commit]);
    assert_eq!(info.message, "land klmnopqrstuvwxyzklmnopqrstuvwxyz (land)\n");
    assert_eq!(world.integration(), integration);
}

#[test]
fn non_blob_resolution_at_conflicted_path_is_refused_without_state() {
    let world = World::new();
    let squash = world.squash(&[("a.txt", "squash\n")]);
    let origin = world.move_origin(&[("a.txt", "origin\n")]);
    let entry = format!("160000 commit {}\ta.txt\n", world.base);
    let gitlink = git_oid(world.fx.path(), &["mktree"], Some(entry.as_bytes()));
    let resolution = commit(world.fx.path(), &gitlink, std::slice::from_ref(&origin), "resolve\n");
    let before = world.fx.observe();

    let git = &world.git;
    for attempt in 1..=2 {
        let answer = with_land_log(git, |log| {
            let join = Join::new(git, log, &System);
            land_batch_checked_with_resolution(
                git, log, &join, &System, &refs(), &squash, &resolution, ACTOR, Some(&REQUIRE_NONE), &NO_RECEIPTS,
            )
        });
        assert!(
            matches!(&answer, Err(LandError::Git(e)) if e.stderr == "not a blob: \"a.txt\" is a \"commit\""),
            "attempt {attempt}: {answer:?}"
        );
        assert_eq!(world.integration(), origin, "attempt {attempt}");
        assert!(!world.fx.common().join("wuji").join("landing.json").exists(), "attempt {attempt}");
        assert!(oplog::read_op_log_in(oplog_files::Files::at(&world.fx.common()).store()).unwrap().records.is_empty(), "attempt {attempt}");
        assert_eq!(world.fx.observe(), before, "attempt {attempt}");
    }
}
