use crate::support::with_land_log;
use wuji_system::System;
use super::{Prepared, ACTOR, MAIN};
use crate::land_restore::{owed_ops::{locked, raw, refs}, support::{require_evidence_done, Fixture, REQUIRE_NONE}};
use gitio::Git;
use std::path::Path;
use wuji_api::{GitRefs, GitRepo};
use wuji_types::{BatchLandAnswer, Receipts, SquashAnswer};

impl Prepared {
    pub fn new() -> Self {
        let f = Fixture::new(); let base = f.git.read_ref(MAIN).unwrap().unwrap();
        let remote_path = f.git.repo().join("rit3-remote.git");
        raw(&f, &["init", "--bare", "--quiet", remote_path.to_str().unwrap()]);
        raw(&f, &["remote", "add", "origin", remote_path.to_str().unwrap()]);
        raw(&f, &["push", "--quiet", "origin", &format!("{base}:{MAIN}")]);
        let SquashAnswer::Made(squash) = locked(&f, || with_land_log(&f.git, |log| land::squash_with_commit_hooks_settling(&f.git, log, &join::Join::new(&f.git, log, &System), &refs(), "core", ACTOR, None, &Receipts(&|_: &Path| false))).map(|settled| settled.answer)) else {
            panic!("fresh fixture must squash");
        };
        let new = squash.commit.clone();
        assert_eq!(locked(&f, || with_land_log(&f.git, |log| land::land_batch_checked_settling(&f.git, log, &join::Join::new(&f.git, log, &System), &System, &refs(), &squash, ACTOR, Some(&REQUIRE_NONE), &Receipts(&|_: &Path| false))).map(require_evidence_done)), BatchLandAnswer::Landed { integration: new.clone() });
        let remote = Git::new(remote_path);
        Self { f, base, new, squash, remote }
    }
}
