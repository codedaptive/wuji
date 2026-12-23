use git_memory::GitMemory;
use join::{JoinError, MappedReplay, Receipts, ReplayResult};
use std::{path::Path, sync::Arc};
use system_memory::Memory;
use wuji_api::{GitObjects, GitRefs};
use wuji_types::{Oid, Person, RefUpdate, UpdateRefsOutcome};

pub const TOPIC: &str = "refs/heads/topic";
pub const MAIN: &str = "refs/heads/main";

pub struct Fixture {
    pub git: GitMemory,
    pub files: Arc<Memory>,
}

impl Fixture {
    pub fn new() -> Self {
        let files = Arc::new(Memory::new());
        let top = if cfg!(windows) { r"C:\repo" } else { "/repo" };
        Self { git: GitMemory::new(top).with_files(files.clone()), files }
    }

    pub fn tree(&self, files: &[(&str, &[u8])]) -> Oid {
        let blobs: Vec<(String, Oid)> =
            files.iter().map(|(path, bytes)| (path.to_string(), self.git.write_blob(bytes).unwrap())).collect();
        self.git.tree_of_files(&blobs).unwrap()
    }

    pub fn commit(&self, files: &[(&str, &[u8])], parents: &[&Oid], message: &str, who: &Person) -> Oid {
        let parents: Vec<Oid> = parents.iter().map(|parent| (*parent).clone()).collect();
        self.git.commit_tree(&self.tree(files), &parents, message, Some(who), Some(&committer())).unwrap()
    }

    pub fn set_ref(&self, name: &str, id: &Oid) {
        let old = self.git.read_ref(name).unwrap();
        let update = RefUpdate { refname: name.into(), old, new: id.clone() };
        assert_eq!(self.git.update_refs(&[update]).unwrap(), UpdateRefsOutcome::Updated);
    }

    pub fn anchor(&self, onto: &Oid, topic: &Oid) {
        self.set_ref(TOPIC, topic);
        self.set_ref(MAIN, onto);
    }

    pub fn refs(&self) -> Vec<(Oid, String)> {
        self.git.list_refs("refs/").unwrap()
    }

    pub fn blob(&self, tree_or_commit: &Oid, path: &str) -> Vec<u8> {
        let id = self.git.tree_entry(tree_or_commit, Path::new(path)).unwrap().unwrap();
        self.git.object_bytes(&[id]).unwrap().remove(0)
    }

    pub fn blob_id(&self, tree_or_commit: &Oid, path: &str) -> Oid {
        self.git.tree_entry(tree_or_commit, Path::new(path)).unwrap().unwrap()
    }
}

fn committer() -> Person {
    Person { name: "Replay Committer".into(), email: "committer@example.invalid".into(), date: Some("1700000999 +0000".into()) }
}

pub fn author(name: &str, date: &str) -> Person {
    Person { name: name.into(), email: "author@example.invalid".into(), date: Some(date.into()) }
}

pub fn mapped(f: &Fixture, base: &Oid, onto: &Oid) -> Result<MappedReplay, JoinError> {
    join::replay_mapped_settling(&f.git, base, TOPIC, onto, &Receipts(&|_: &Path| false)).map(|settled| {
        assert!(settled.settled.is_empty());
        settled.answer
    })
}

pub fn mapped_by_id(f: &Fixture, base: &Oid, tip: &Oid, onto: &Oid) -> Result<MappedReplay, JoinError> {
    join::replay_mapped_by_id_settling(&f.git, base, tip, onto, &Receipts(&|_: &Path| false)).map(|settled| {
        assert!(settled.settled.is_empty());
        settled.answer
    })
}

pub fn replayed(f: &Fixture, base: &Oid, onto: &Oid) -> ReplayResult {
    let settled = join::replay_settling(&f.git, &*f.files, base, TOPIC, onto, &Receipts(&|_: &Path| false)).unwrap();
    assert!(settled.settled.is_empty());
    settled.answer
}

pub fn pairs(out: &MappedReplay) -> Vec<(Oid, Oid)> {
    out.mapped.iter().map(|entry| (entry.source.clone(), entry.replayed.clone())).collect()
}

pub fn clean(result: &ReplayResult) -> Oid {
    match result {
        ReplayResult::Clean(id) => id.clone(),
        other => panic!("expected clean replay_mapped: {other:?}"),
    }
}

pub fn shape(f: &Fixture, tip: &Oid, stop: &Oid) -> Vec<(Oid, String, Person)> {
    let mut chain = Vec::new();
    let mut at = tip.clone();
    while &at != stop {
        let info = f.git.commit_info(&at).unwrap();
        assert_eq!(info.parents.len(), 1, "a replayed chain is linear");
        chain.push((info.tree, info.message, info.author));
        at = info.parents[0].clone();
    }
    chain.reverse();
    chain
}

pub fn assert_mapped_one_by_one(f: &Fixture, out: &MappedReplay, onto: &Oid) {
    let mut running = onto.clone();
    for entry in &out.mapped {
        if entry.replayed == running {
            continue;
        }
        let (made, from) = (f.git.commit_info(&entry.replayed).unwrap(), f.git.commit_info(&entry.source).unwrap());
        assert_eq!(made.parents, vec![running.clone()], "source {} replayed as {}: parents", entry.source, entry.replayed);
        assert_eq!((made.message, made.author), (from.message, from.author), "source {}: message and author", entry.source);
        running = entry.replayed.clone();
    }
    let tip = match &out.result {
        ReplayResult::Clean(tip) => tip,
        ReplayResult::Conflicted { replayed_tip, .. } => replayed_tip,
    };
    assert_eq!(tip, &running, "the result's tip is the last mapped commit");
}
