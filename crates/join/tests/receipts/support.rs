use gitio::{Git, Oid};
use join::{JoinRunError, Partner};
use std::path::Path;
use oplog::{with_lock, KillPidProbe, LockName};
use testkit::{raw_git, RawGitOpts, TestRepo};

pub const ZONE: &str = "zit-zone";
pub const ZONE_REF: &str = "refs/heads/zone/zit-zone";
pub const FIRST_REF: &str = "refs/heads/request/first";
pub const SECOND_REF: &str = "refs/heads/request/second";
pub const ACTOR: &str = "receipts-caller";
pub const RECEIPT: &str = "receipts/check.json";
pub const REAL_REQUEST_REF: &str = "refs/heads/req/zit-zone/zit";

pub fn receipt(path: &Path) -> bool { path.starts_with("receipts") }
pub fn partner(zone: &str, tip: &Oid) -> Partner {
    Partner { zone: zone.into(), request: None, tip: tip.clone() }
}

pub struct Fixture { pub repo: TestRepo, pub git: Git }

impl Fixture {
    pub fn new() -> Self {
        let repo = TestRepo::new().unwrap();
        let git = Git::new(&repo.path);
        Self { repo, git }
    }

    pub fn run(&self, args: &[&str], stdin: Option<&[u8]>, index: bool) -> Vec<u8> {
        let mut opts = RawGitOpts { stdin: stdin.map(<[u8]>::to_vec), ..RawGitOpts::default() };
        if index {
            opts.env = vec![("GIT_INDEX_FILE".into(), self.repo.path.join(".git/oracle-index").into_os_string())];
        }
        raw_git(&self.repo.path, args, &opts).stdout
    }

    pub fn oid(&self, args: &[&str], stdin: Option<&[u8]>, index: bool) -> Oid {
        Oid::parse(std::str::from_utf8(&self.run(args, stdin, index)).unwrap().trim_end()).unwrap()
    }

    pub fn commit(&self, files: &[(&str, &[u8])], parent: Option<&Oid>, message: &str) -> Oid {
        self.run(&["read-tree", "--empty"], None, true);
        for (path, bytes) in files {
            let blob = self.oid(&["hash-object", "-w", "--stdin"], Some(bytes), false);
            self.run(&["update-index", "--add", "--cacheinfo", "100644", blob.as_str(), path], None, true);
        }
        let tree = self.oid(&["write-tree"], None, true);
        let mut args = vec!["commit-tree", tree.as_str()];
        if let Some(parent) = parent { args.extend(["-p", parent.as_str()]); }
        let env = [("GIT_AUTHOR_NAME", "Author"), ("GIT_AUTHOR_EMAIL", "author@example.invalid"),
            ("GIT_AUTHOR_DATE", "1700000000 +0000"), ("GIT_COMMITTER_NAME", "Committer"),
            ("GIT_COMMITTER_EMAIL", "committer@example.invalid"), ("GIT_COMMITTER_DATE", "1700000999 +0000")]
            .map(|(name, value)| (name.into(), value.into())).to_vec();
        let opts = RawGitOpts { stdin: Some(message.as_bytes().to_vec()), env, cwd: None };
        Oid::parse(std::str::from_utf8(&raw_git(&self.repo.path, &args, &opts).stdout).unwrap().trim_end()).unwrap()
    }

    pub fn update(&self, name: &str, oid: &Oid) {
        self.run(&["update-ref", name, oid.as_str()], None, false);
    }

    pub fn checkout(&self, branch: &str) {
        self.run(&["checkout", "--force", branch], None, false);
    }

    pub fn caller<T>(&self, work: impl FnOnce() -> Result<T, JoinRunError>) -> T {
        let common = self.repo.path.join(".git");
        match with_lock(&self.git, &common, &LockName::Join(ZONE.into()), ACTOR, &KillPidProbe, || {
            oplog::recover(&self.git, &common).map_err(JoinRunError::Oplog)?; work()
        }) {
            Ok(value) => value, Err(other) => panic!("caller: {other:?}"),
        }
    }

    pub fn contents(&self, revision: &Oid, path: &str) -> Vec<u8> {
        self.run(&["show", &format!("{}:{path}", revision.as_str())], None, false)
    }

    pub fn names(&self, revision: &Oid) -> Vec<u8> {
        self.run(&["ls-tree", "-r", "--name-only", revision.as_str()], None, false)
    }
}
