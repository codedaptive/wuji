use git_memory::GitMemory;
use wuji_types::{JoinAnswer, Partner, ResolvedBase, Oid, Person, Receipts, RefUpdate, Settled, UpdateRefsOutcome};
use oplog_memory::LogMemory;
use std::{path::Path, sync::Arc};
use system_memory::Memory;
use wuji_api::{FileSystem, GitObjects, GitRefs};

pub const ZONE: &str = "zit-zone";
pub const ZONE_REF: &str = "refs/heads/zone/zit-zone";
pub const FIRST_REF: &str = "refs/heads/request/first";
pub const SECOND_REF: &str = "refs/heads/request/second";
pub const ACTOR: &str = "receipts-caller";
pub const RECEIPT: &str = "receipts/check.json";
pub const REAL_REQUEST_REF: &str = "refs/heads/req/zit-zone/zit";

pub fn top() -> &'static Path {
    Path::new(if cfg!(windows) { r"C:\repo" } else { "/repo" })
}

pub fn receipt(path: &Path) -> bool {
    path.starts_with("receipts")
}

pub fn partner(zone: &str, tip: &Oid) -> Partner {
    Partner { zone: zone.into(), request: None, tip: tip.clone() }
}

pub struct Fixture {
    pub git: GitMemory,
    pub files: Arc<Memory>,
}

impl Fixture {
    pub fn new() -> Self {
        let files = Arc::new(Memory::new());
        files.create_dir_all(top()).unwrap();
        Self { git: GitMemory::new(top()).with_files(files.clone()), files }
    }

    pub fn tree(&self, files: &[(&str, &[u8])]) -> Oid {
        let blobs: Vec<(String, Oid)> =
            files.iter().map(|(path, bytes)| (path.to_string(), self.git.write_blob(bytes).unwrap())).collect();
        self.git.tree_of_files(&blobs).unwrap()
    }

    pub fn commit(&self, files: &[(&str, &[u8])], parent: Option<&Oid>, message: &str) -> Oid {
        let parents: Vec<Oid> = parent.into_iter().cloned().collect();
        let author = Person { name: "Author".into(), email: "author@example.invalid".into(), date: Some("1700000000 +0000".into()) };
        let committer = Person { name: "Committer".into(), email: "committer@example.invalid".into(), date: Some("1700000999 +0000".into()) };
        self.git.commit_tree(&self.tree(files), &parents, message, Some(&author), Some(&committer)).unwrap()
    }

    pub fn update(&self, name: &str, id: &Oid) {
        let old = self.git.read_ref(name).unwrap();
        let update = RefUpdate { refname: name.into(), old, new: id.clone() };
        assert_eq!(self.git.update_refs(&[update]).unwrap(), UpdateRefsOutcome::Updated);
    }

    pub fn contents(&self, revision: &Oid, path: &str) -> Vec<u8> {
        let blob = self.git.tree_entry(revision, Path::new(path)).unwrap().unwrap();
        self.git.object_bytes(&[blob]).unwrap().remove(0)
    }

    pub fn join(&self, log: &LogMemory<'_, GitMemory>, request_ref: &str, receipts: &Receipts<'_>) -> Settled<JoinAnswer> {
        join::join_settling(&self.git, log, &*self.files, top(), ZONE, request_ref, ACTOR, receipts).unwrap()
    }

    pub fn resolve(&self, log: &LogMemory<'_, GitMemory>, tree: &Oid, receipts: &Receipts<'_>) -> Settled<(JoinAnswer, Option<ResolvedBase>)> {
        join::resolve_on_base_settling(&self.git, log, &*self.files, top(), tree, ACTOR, receipts).unwrap()
    }
}
