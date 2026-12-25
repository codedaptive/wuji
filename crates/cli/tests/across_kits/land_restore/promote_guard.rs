// codechi:test rit
#![cfg(unix)]
use super::guard_install_fixture::put_ccwuji_on_path;
use super::guard_world::{no_signing, refs};
use super::support::{commit, git_out, tree};
use crate::support::with_land_log;
use gitio::Git;
use land::{guard_install_chained, promote, read_guard_file};
use testkit::{raw_git_output, RawGitOpts, TestRepo};
use wuji_api::{GitRefs, GitRepo};
use wuji_system::System;
use wuji_types::Oid;

const CANDIDATE: &str = "refs/heads/candidate";

fn protected() -> Vec<String> {
    vec!["candidate".into()]
}

struct World {
    repo: TestRepo,
    _elsewhere: TestRepo,
    git: Git,
    remote: Git,
    c1: Oid,
    c2: Oid,
}

impl World {
    fn new() -> Self {
        let repo = TestRepo::new().unwrap();
        let at = repo.path.as_path();
        let git = Git::new(at);
        no_signing(at);
        let base = commit(at, &tree(at, b"base"), &[], "base\n");
        let c1 = commit(at, &tree(at, b"one"), std::slice::from_ref(&base), "one\n");
        let c2 = commit(at, &tree(at, b"two"), std::slice::from_ref(&c1), "two\n");
        let elsewhere = TestRepo::new().unwrap();
        let bare = elsewhere.path.join("remote.git");
        git_out(&elsewhere.path, &["init", "--bare", "--object-format=sha1", bare.to_str().unwrap()], None);
        git_out(at, &["remote", "add", "origin", bare.to_str().unwrap()], None);
        for name in ["refs/heads/main", "refs/heads/integration"] {
            git_out(at, &["update-ref", name, base.as_str()], None);
        }
        for (name, oid) in [("main", &base), ("fixture-line", &c2)] {
            git_out(at, &["push", "origin", &format!("{oid}:refs/heads/{name}")], None);
        }
        guard_install_chained(&git, &System, &refs(), None, &protected()).unwrap();
        assert_eq!(read_guard_file(&git, &System).unwrap().unwrap().protected, protected());
        let hooks = git.common_dir().unwrap().join("hooks");
        for name in ["reference-transaction", "pre-push"] {
            let hook = hooks.join(name);
            assert!(hook.is_file(), "{name} is not installed");
            put_ccwuji_on_path(&hook);
        }
        Self { repo, _elsewhere: elsewhere, git, remote: Git::new(bare), c1, c2 }
    }

    fn promote(&self, oid: &Oid) {
        with_land_log(&self.git, |log| {
            promote(&self.git, log, &refs(), &protected(), "candidate", oid.as_str(), "zit@host")
        }).unwrap();
    }

    fn refused(&self, args: &[&str]) -> String {
        let output = raw_git_output(&self.repo.path, args, &RawGitOpts::default());
        assert!(!output.status.success(), "{args:?}: {output:?}");
        String::from_utf8_lossy(&[output.stdout, output.stderr].concat()).into_owned()
    }

    fn assert_candidate(&self, oid: &Oid) {
        assert_eq!(self.git.read_ref(CANDIDATE).unwrap().as_ref(), Some(oid));
        assert_eq!(self.remote.read_ref(CANDIDATE).unwrap().as_ref(), Some(oid));
    }
}

#[test]
fn direct_moves_are_refused_and_promote_moves_are_allowed() {
    let world = World::new();
    world.promote(&world.c1);
    assert_eq!(
        world.refused(&["update-ref", CANDIDATE, world.c2.as_str()]),
        "only Wuji moves refs/heads/candidate\n\
         owner: whoever publishes this repository\n\
         next: move it forward with `ccwuji promote candidate <commit>`\n\
         fatal: in 'prepared' phase, update aborted by the reference-transaction hook\n"
    );
    assert_eq!(
        world.refused(&["push", "origin", &format!("{}:{CANDIDATE}", world.c2)]),
        format!(
            "only Wuji pushes refs/heads/candidate to origin\n\
             owner: whoever publishes this repository\n\
             next: move it forward with `ccwuji promote candidate <commit>`\n\
             error: failed to push some refs to '{}'\n",
            world.remote.repo().display()
        )
    );
    world.assert_candidate(&world.c1);
    world.promote(&world.c2);
    world.assert_candidate(&world.c2);
}
