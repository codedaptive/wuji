use git_memory::GitMemory;
use join_memory::JoinMemory;
use land::{land_batch_checked_settling, BatchLandAnswer, EvidenceChecked, LandError, LandRefs, Squash};
use oplog_memory::LogMemory;
use std::path::Path;
use system_memory::Memory;
use wuji_api::{FileSystem, GitObjects, GitRefs};
use wuji_types::{ChangeId, Oid, Receipts, RefUpdate, UpdateRefsOutcome};

pub const ID_A: &str = "klmnopqrstuvwxyzklmnopqrstuvwxyz";
pub const ID_B: &str = "zyxwvutsrqponmlkzyxwvutsrqponmlk";
pub const ACTOR: &str = "zit@host";
pub const SQUASH_FILES: [(&str, &str); 2] = [("a.txt", "base\n"), ("s.txt", "squash\n")];
pub const ORIGIN_FILES: [(&str, &str); 2] = [("a.txt", "base\n"), ("o.txt", "origin\n")];
pub const MERGED_FILES: [(&str, &str); 3] = [("a.txt", "base\n"), ("o.txt", "origin\n"), ("s.txt", "squash\n")];

pub struct Fixture {
    pub git: GitMemory,
    pub fs: Memory,
    pub base: Oid,
}

pub fn refs() -> LandRefs {
    LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }
}

pub fn state_text(id: &str, squash: &Oid, origin: &Oid, integration: &Oid) -> String {
    format!("{{\"change_id\":\"{id}\",\"zone\":\"land\",\"squash\":\"{squash}\",\"origin_at_start\":\"{origin}\",\"integration\":\"{integration}\"}}\n")
}

impl Fixture {
    pub fn new() -> Self {
        let git = GitMemory::new("/repo");
        let fs = Memory::new();
        let tree = tree(&git, &[("a.txt", "base\n")]);
        let base = git.commit_tree(&tree, &[], "base\n", None, None).unwrap();
        let fx = Self { git, fs, base };
        fx.set_branch("main", &fx.base);
        fx.set_branch("integration", &fx.base);
        fx
    }

    pub fn set_branch(&self, name: &str, commit: &Oid) {
        let refname = format!("refs/heads/{name}");
        let old = self.git.read_ref(&refname).unwrap();
        assert_eq!(self.git.update_refs(&[RefUpdate { refname, old, new: commit.clone() }]).unwrap(), UpdateRefsOutcome::Updated);
    }

    pub fn branch(&self, name: &str) -> Oid {
        self.git.read_ref(&format!("refs/heads/{name}")).unwrap().unwrap()
    }

    pub fn commit(&self, files: &[(&str, &str)], parents: &[Oid], message: &str) -> Oid {
        self.git.commit_tree(&tree(&self.git, files), parents, message, None, None).unwrap()
    }

    pub fn move_origin(&self, files: &[(&str, &str)]) -> Oid {
        let moved = self.commit(files, std::slice::from_ref(&self.base), "origin moved\n");
        self.set_branch("main", &moved);
        self.set_branch("integration", &moved);
        moved
    }

    pub fn squash(&self, parent: &Oid, files: &[(&str, &str)], id: &str) -> Squash {
        self.squash_zone(parent, files, id, "land")
    }

    pub fn squash_zone(&self, parent: &Oid, files: &[(&str, &str)], id: &str, zone: &str) -> Squash {
        let message = format!("{zone}: squash\n\nWuji-Change-Id: {id}\nWuji-Zone: {zone}\nWuji-Request: r1\n");
        Squash { commit: self.commit(files, std::slice::from_ref(parent), &message), change_id: ChangeId::parse(id).unwrap(), source: parent.clone(), requests: vec!["r1".into()] }
    }

    pub fn landing_json(&self) -> Option<String> {
        self.fs.read(Path::new("/repo/.git/wuji/landing.json")).unwrap().map(|b| String::from_utf8(b).unwrap())
    }

    pub fn write_state(&self, text: &str) {
        self.fs.write_whole(Path::new("/repo/.git/wuji/landing.json"), text.as_bytes()).unwrap();
    }

    pub fn land(&self, log: &LogMemory<'_, GitMemory>, join: &JoinMemory<'_, GitMemory>, squash: &Squash) -> Result<BatchLandAnswer, LandError> {
        let answer = land_batch_checked_settling(&self.git, log, join, &self.fs, &refs(), squash, ACTOR, Some(&crate::require_none::REQUIRE_NONE), &Receipts(&|_: &Path| false))?;
        match answer.answer { EvidenceChecked::Done(answer) => Ok(answer), other => panic!("unexpected evidence answer: {other:?}") }
    }
}

pub fn tree(git: &GitMemory, files: &[(&str, &str)]) -> Oid {
    let entries = files.iter().map(|(path, text)| (path.to_string(), git.write_blob(text.as_bytes()).unwrap())).collect::<Vec<_>>();
    git.tree_of_files(&entries).unwrap()
}
