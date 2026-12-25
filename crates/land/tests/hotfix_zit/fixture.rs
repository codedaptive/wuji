use git_memory::GitMemory;
use oplog_memory::LogMemory;
use std::path::{Path, PathBuf};
use system_memory::Memory;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs, GitRemote, GitRepo};
use wuji_types::{
    ChangeId, EvidenceRule, HotfixRule, LandRefs, Oid, PushLease, PushOutcome, PushRef, RecordEvidenceAnswer,
    RefUpdate, Squash,
};

pub const ACTOR: &str = "zit@host";
pub const SQUASH_REF: &str = "refs/wuji/squash/land";
pub const NOT_GUARDED: Option<(&'static GitMemory, &'static LogMemory<'static, GitMemory>)> = None;
const ID: &str = "klmnopqrstuvwxyzklmnopqrstuvwxyz";

pub fn refs() -> LandRefs {
    LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }
}

pub fn rule() -> EvidenceRule { EvidenceRule { land: vec![], publish: vec![] } }
pub fn hotfix_rule() -> HotfixRule { HotfixRule { names: vec!["hotfix-proof".into()] } }

pub fn commit(git: &GitMemory, files: &[(&str, &str)], parents: &[Oid], message: &str) -> Oid {
    let entries: Vec<_> = files.iter().map(|(path, text)| ((*path).to_string(), git.write_blob(text.as_bytes()).unwrap())).collect();
    let tree = git.tree_of_files(&entries).unwrap();
    git.commit_tree(&tree, parents, message, None, None).unwrap()
}

pub fn record(git: &GitMemory, log: &LogMemory<'_, GitMemory>, name: &str, commit: &Oid) -> Oid {
    assert!(matches!(land::record_evidence(git, log, name, commit, ACTOR, "", None).unwrap(), RecordEvidenceAnswer::Recorded { .. }));
    git.read_ref(&format!("refs/wuji/evidence/{commit}/{name}")).unwrap().unwrap()
}

pub struct Fixture {
    pub git: GitMemory,
    pub remote: GitMemory,
    pub fs: Memory,
    pub common: PathBuf,
    pub base: Oid,
}

impl Fixture {
    pub fn new() -> Self {
        let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
        let remote = GitMemory::new(if cfg!(windows) { r"C:\remote" } else { "/remote" });
        git.add_remote("origin", &remote);
        let base = commit(&git, &[("a.txt", "base\n")], &[], "base\n");
        let common = git.common_dir().unwrap();
        let fx = Self { git, remote, fs: Memory::new(), common, base };
        fx.set_ref("refs/heads/main", &fx.base);
        fx.set_ref("refs/heads/integration", &fx.base);
        fx.set_ref("refs/heads/wuji-top", &fx.base);
        fx.git.put_on_branch(Path::new(if cfg!(windows) { r"C:\repo" } else { "/repo" }), "refs/heads/wuji-top", None).unwrap();
        fx.push_remote_main(&fx.base);
        fx
    }

    pub fn set_ref(&self, name: &str, oid: &Oid) {
        let old = self.git.read_ref(name).unwrap();
        self.git.update_refs(&[RefUpdate { refname: name.into(), old, new: oid.clone() }]).unwrap();
    }

    pub fn branch(&self, name: &str) -> Oid {
        self.git.read_ref(&format!("refs/heads/{name}")).unwrap().unwrap()
    }

    pub fn remote_main(&self) -> Oid { self.remote.read_ref("refs/heads/main").unwrap().unwrap() }
    pub fn hotfix(&self) -> Oid { self.hotfix_with_message("hotfix\n") }
    pub fn hotfix_with_message(&self, message: &str) -> Oid {
        commit(&self.git, &[("a.txt", "base\n"), ("hotfix.txt", "fix\n")], std::slice::from_ref(&self.base), message)
    }

    pub fn landed(&self) -> Squash {
        let squash = Squash {
            commit: commit(&self.git, &[("a.txt", "base\n"), ("batch.txt", "batch\n")], std::slice::from_ref(&self.base), &format!("batch\n\nWuji-Change-Id: {ID}\nWuji-Zone: land\nWuji-Request: r1\n")),
            change_id: ChangeId::parse(ID).unwrap(), source: self.base.clone(), requests: vec!["r1".into()],
        };
        self.set_ref(SQUASH_REF, &squash.commit);
        self.set_ref("refs/heads/integration", &squash.commit);
        let text = format!("{{\"change_id\":\"{ID}\",\"zone\":\"land\",\"squash\":\"{}\",\"origin_at_start\":\"{}\",\"integration\":\"{}\"}}\n", squash.commit, self.base, squash.commit);
        self.fs.write_whole(&self.common.join("wuji/landing.json"), text.as_bytes()).unwrap();
        squash
    }

    pub fn push_remote_main(&self, oid: &Oid) {
        assert_eq!(self.git.push_labelled("origin", &[PushRef { refname: "refs/heads/main".into(), new: Some(oid.clone()), lease: PushLease::Unleased }], None, false).unwrap(), vec![PushOutcome::Pushed]);
    }

    pub fn landing(&self) -> Option<String> {
        self.fs.read(&self.common.join("wuji/landing.json")).unwrap().map(|v| String::from_utf8(v).unwrap())
    }
}
