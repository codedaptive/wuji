use gitio::Git;
use land::guard_install_chained;
#[cfg(unix)]
use std::path::Path;
use std::path::PathBuf;
use testkit::{raw_git, RawGitOpts, TestRepo};
use wuji_system::System;
use wuji_types::{GuardError, LandRefs};

pub const REFERENCE_TRANSACTION: &[u8] = b"#!/bin/sh\nexec ccwuji guard-hook reference-transaction \"$@\"\n";
pub const PRE_PUSH: &[u8] = b"#!/bin/sh\nexec ccwuji guard-hook pre-push \"$@\"\n";
pub const OLD_PRE_PUSH: &[u8] = b"#!/bin/sh\nexec mortar guard-hook pre-push \"$@\"\n";
pub const USER: &[u8] = b"#!/bin/sh\necho user\n";

pub struct GuardWorld {
    pub repo: TestRepo,
    pub git: Git,
    pub hooks: PathBuf,
}

impl GuardWorld {
    pub fn new() -> Self {
        let repo = TestRepo::new().unwrap();
        let hooks = repo.path.join("custom-hooks");
        std::fs::create_dir(&hooks).unwrap();
        raw_git(&repo.path, &["config", "--local", "core.hooksPath", hooks.to_str().unwrap()], &RawGitOpts::default());
        let git = Git::new(&repo.path);
        Self { repo, git, hooks }
    }

    pub fn install(&self, chain: Option<&str>) -> Result<(), GuardError> {
        guard_install_chained(&self.git, &System, &refs(), chain, &[])
    }

    pub fn config(&self) -> PathBuf {
        self.repo.path.join(".git/wuji/guard.json")
    }

    pub fn chain_folder(&self) -> PathBuf {
        let chain = self.repo.path.join("repo-hooks");
        std::fs::create_dir(&chain).unwrap();
        chain
    }
}

pub fn refs() -> LandRefs {
    LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }
}

#[cfg(unix)]
pub fn no_signing(repo: &Path) {
    raw_git(repo, &["config", "commit.gpgsign", "false"], &RawGitOpts::default());
}
