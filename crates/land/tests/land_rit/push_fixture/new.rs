use super::{Prepared, ACTOR, MAIN};
use crate::{owed_ops::{locked, raw, refs}, support::{require_evidence_done, Fixture, REQUIRE_NONE}};
use gitio::Git;
use join::Receipts;
use land::{BatchLandAnswer, SquashAnswer};
use std::path::Path;

impl Prepared {
    pub fn new() -> Self {
        let f = Fixture::new(); let base = f.git.read_ref(MAIN).unwrap().unwrap();
        let remote_path = f.git.repo.join("rit3-remote.git");
        raw(&f, &["init", "--bare", "--quiet", remote_path.to_str().unwrap()]);
        raw(&f, &["remote", "add", "origin", remote_path.to_str().unwrap()]);
        raw(&f, &["push", "--quiet", "origin", &format!("{base}:{MAIN}")]);
        let SquashAnswer::Made(squash) = locked(&f, || land::squash_with_commit_hooks_settling(&f.git, &refs(), "core", ACTOR, None, &Receipts(&|_: &Path| false)).map(|settled| settled.answer)) else {
            panic!("fresh fixture must squash");
        };
        let new = squash.commit.clone();
        assert_eq!(locked(&f, || land::land_batch_checked_settling(&f.git, &refs(), &squash, ACTOR, Some(&REQUIRE_NONE), &Receipts(&|_: &Path| false)).map(require_evidence_done)), BatchLandAnswer::Landed { integration: new.clone() });
        let remote = Git::new(remote_path);
        Self { f, base, new, squash, remote }
    }
}
