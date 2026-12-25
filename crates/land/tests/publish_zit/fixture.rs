use git_memory::GitMemory;
use oplog_memory::LogMemory;
use std::path::{Path, PathBuf};
use system_memory::Memory;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs, GitRemote, GitRepo, LogOps};
use wuji_types::{ChangeId, LandRefs, MarkedRecord, Oid, Op, OpPhase, OpResult, PushLease, PushOutcome, PushRef, RefMove, RefUpdate, RemoteIntentOutcome, Squash};

pub const PAST_SQUASH_FILES: [(&str, &str); 3] = [("a.txt", "base\n"), ("o.txt", "other\n"), ("s.txt", "squash\n")];
pub const ID_A: &str = "klmnopqrstuvwxyzklmnopqrstuvwxyz";
pub const ACTOR: &str = "zit@host";
pub const BASE_FILES: [(&str, &str); 1] = [("a.txt", "base\n")];
pub const SQUASH_FILES: [(&str, &str); 2] = [("a.txt", "base\n"), ("s.txt", "squash\n")];
pub const OTHER_FILES: [(&str, &str); 2] = [("a.txt", "base\n"), ("o.txt", "other\n")];
pub const SQUASH_REF: &str = "refs/wuji/squash/land";
pub const OPEN_PUSH_OP_ID: &str = "zit-open-push";
pub const NOT_GUARDED: Option<(&'static GitMemory, &'static LogMemory<'static, GitMemory>)> = None;

pub struct Fixture {
    pub git: GitMemory,
    pub remote: GitMemory,
    pub fs: Memory,
    pub common: PathBuf,
    pub base: Oid,
}

pub fn refs() -> LandRefs {
    LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }
}

pub fn state_text(id: &str, squash: &Oid, origin: &Oid, integration: &Oid) -> String {
    format!("{{\"change_id\":\"{id}\",\"zone\":\"land\",\"squash\":\"{squash}\",\"origin_at_start\":\"{origin}\",\"integration\":\"{integration}\"}}\n")
}

pub fn commit(git: &GitMemory, files: &[(&str, &str)], parents: &[Oid], message: &str) -> Oid {
    let entries: Vec<_> = files.iter().map(|(path, text)| ((*path).to_string(), git.write_blob(text.as_bytes()).unwrap())).collect();
    let tree = git.tree_of_files(&entries).unwrap();
    git.commit_tree(&tree, parents, message, None, None).unwrap()
}

impl Fixture {
    pub fn new() -> Self {
        let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
        let remote = GitMemory::new(if cfg!(windows) { r"C:\remote" } else { "/remote" });
        git.add_remote("origin", &remote);
        let base = commit(&git, &BASE_FILES, &[], "base\n");
        let common = git.common_dir().unwrap();
        let fx = Self { git, remote, fs: Memory::new(), common, base };
        fx.set_ref("refs/heads/main", &fx.base);
        fx.set_ref("refs/heads/integration", &fx.base);
        fx.set_ref("refs/heads/wuji-top", &fx.base);
        fx.git.put_on_branch(Path::new(if cfg!(windows) { r"C:\repo" } else { "/repo" }), "refs/heads/wuji-top", None).unwrap();
        fx.push_remote_main(&fx.base);
        fx
    }

    pub fn landed() -> (Self, Squash) {
        let fx = Self::new();
        let squash = fx.squash(&fx.base, &SQUASH_FILES);
        fx.set_ref(SQUASH_REF, &squash.commit);
        fx.set_ref("refs/heads/integration", &squash.commit);
        fx.fs.write_whole(&fx.common.join("wuji/landing.json"), state_text(ID_A, &squash.commit, &fx.base, &squash.commit).as_bytes()).unwrap();
        (fx, squash)
    }

    pub fn set_ref(&self, refname: &str, commit: &Oid) {
        let old = self.git.read_ref(refname).unwrap();
        self.git.update_refs(&[RefUpdate { refname: refname.into(), old, new: commit.clone() }]).unwrap();
    }

    pub fn branch(&self, name: &str) -> Oid {
        self.git.read_ref(&format!("refs/heads/{name}")).unwrap().unwrap()
    }

    pub fn remote_main(&self) -> Option<Oid> {
        self.remote.read_ref("refs/heads/main").unwrap()
    }

    pub fn squash(&self, parent: &Oid, files: &[(&str, &str)]) -> Squash {
        Squash {
            commit: commit(&self.git, files, std::slice::from_ref(parent), &format!("land: squash of r1\n\nWuji-Change-Id: {ID_A}\nWuji-Zone: land\nWuji-Request: r1\n")),
            change_id: ChangeId::parse(ID_A).unwrap(), source: parent.clone(), requests: vec!["r1".into()],
        }
    }

    pub fn someone_else_pushes(&self, branch: &str) -> Oid {
        self.someone_else_pushes_on(&self.base, &OTHER_FILES, branch)
    }

    pub fn someone_else_pushes_on(&self, parent: &Oid, files: &[(&str, &str)], branch: &str) -> Oid {
        let moved = commit(&self.git, files, std::slice::from_ref(parent), "other\n");
        assert_eq!(self.git.push_labelled("origin", &[PushRef { refname: format!("refs/heads/{branch}"), new: Some(moved.clone()), lease: PushLease::Unleased }], None, false).unwrap(), vec![PushOutcome::Pushed]);
        moved
    }

    pub fn landing_json(&self) -> Option<String> {
        self.fs.read(&self.common.join("wuji/landing.json")).unwrap().map(|bytes| String::from_utf8(bytes).unwrap())
    }

    pub fn open_push_intent(&self, log: &LogMemory<'_, GitMemory>, new: &Oid) {
        let op = Op {
            op_id: OPEN_PUSH_OP_ID.into(), key: format!("publish-push:origin:refs/heads/main:{}:{new}", self.base),
            kind: "publish-push".into(), actor: ACTOR.into(), reason: "publish-push opened by the fixture".into(),
            at: 946_684_800, moves: vec![RefMove { refname: "refs/heads/main".into(), old: Some(self.base.clone()), new: new.clone() }],
        };
        assert!(matches!(log.open_remote_intent(&op, "origin").unwrap(), RemoteIntentOutcome::Opened(_)));
    }

    pub fn push_remote_main(&self, commit: &Oid) {
        assert_eq!(self.git.push_labelled("origin", &[PushRef { refname: "refs/heads/main".into(), new: Some(commit.clone()), lease: PushLease::Unleased }], None, false).unwrap(), vec![PushOutcome::Pushed]);
    }

    pub fn push_records(&self, log: &LogMemory<'_, GitMemory>) -> Vec<MarkedRecord> {
        log.read_marked_log().unwrap().records.into_iter().filter(|record| record.record.kind == "publish-push").collect()
    }

    pub fn push_log(&self, log: &LogMemory<'_, GitMemory>) -> Vec<(OpPhase, Option<OpResult>, Option<String>)> {
        self.push_records(log).into_iter().map(|marked| (marked.record.phase, marked.record.result, marked.remote)).collect()
    }
}
