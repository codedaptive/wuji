use crate::support::with_land_log;
use wuji_system::System;
use super::{Prepared, ACTOR};
use crate::land_restore::{owed_ops::{locked, raw, refs}, support::{require_evidence_done, REQUIRE_NONE}};
use wuji_types::Receipts;
use land::Squash;
use std::path::Path;

impl Prepared {
    pub fn batch() -> Self {
        let mut p = Self::new(); let tree = p.f.git.commit_info(&p.new).unwrap().tree;
        let commit = p.f.git.commit_tree(&tree, std::slice::from_ref(&p.new),
            "second squash\n\nWuji-Change-Id: llllllllllllllllllllllllllllllll\nWuji-Zone: second\n", None, None).unwrap();
        let squash = Squash { commit: commit.clone(), change_id: wuji_types::ChangeId::parse(crate::land_restore::batch_fixture::IDS[1]).unwrap(),
            source: p.f.source.clone(), requests: vec![] };
        raw(&p.f, &["update-ref", "refs/wuji/squash/second", commit.as_str()]);
        assert_eq!(locked(&p.f, || with_land_log(&p.f.git, |log| land::land_batch_checked_settling(&p.f.git, log, &join::Join::new(&p.f.git, &System), &System, &refs(), &squash, ACTOR, Some(&REQUIRE_NONE), &Receipts(&|_: &Path| false))).map(require_evidence_done)),
            land::BatchLandAnswer::Landed { integration: commit.clone() });
        p.new = commit; p
    }
}
