use gitio::{Git, Oid};
use join::{AbsorbAnswer, JoinRunError};
use oplog::{with_lock, KillPidProbe, LockName};
use std::ffi::OsString;
use testkit::{raw_git, RawGitOpts, TestRepo};

pub const ZONE: &str = "zit-zone";
pub const ZONE_REF: &str = "refs/heads/zone/zit-zone";
pub const REQUEST_REF: &str = "refs/heads/request/zit";
pub const ACTOR: &str = "absorb-caller";
pub const PATH: &str = "story";

pub struct Fixture { pub repo: TestRepo, pub git: Git }

impl Fixture {
    pub fn new() -> Self {
        let repo = TestRepo::new().unwrap();
        let git = Git::new(&repo.path);
        Self { repo, git }
    }

    pub fn run(&self, args: &[&str], stdin: Option<&[u8]>, index: bool) -> String {
        let mut opts = RawGitOpts { stdin: stdin.map(<[u8]>::to_vec), ..RawGitOpts::default() };
        if index {
            opts.env = vec![("GIT_INDEX_FILE".into(), self.repo.path.join(".git/absorb-index").into_os_string())];
        }
        String::from_utf8(raw_git(&self.repo.path, args, &opts).stdout).unwrap()
    }

    pub fn oid(&self, args: &[&str], stdin: Option<&[u8]>, index: bool) -> Oid {
        Oid::parse(self.run(args, stdin, index).trim_end()).unwrap()
    }

    pub fn tree(&self, bytes: &[u8], mode: &str) -> Oid {
        let blob = self.oid(&["hash-object", "-w", "--stdin"], Some(bytes), false);
        self.run(&["read-tree", "--empty"], None, true);
        self.run(&["update-index", "--add", "--cacheinfo", mode, blob.as_str(), PATH], None, true);
        self.oid(&["write-tree"], None, true)
    }

    pub fn commit(&self, bytes: &[u8], mode: &str, parent: Option<&Oid>, message: &str) -> Oid {
        let tree = self.tree(bytes, mode);
        let mut args = vec!["commit-tree", tree.as_str()];
        if let Some(parent) = parent { args.extend(["-p", parent.as_str()]); }
        let env = [
            ("GIT_AUTHOR_NAME", "Fixture Author"), ("GIT_AUTHOR_EMAIL", "author@example.invalid"),
            ("GIT_AUTHOR_DATE", "1700000000 +0530"), ("GIT_COMMITTER_NAME", "Fixture Committer"),
            ("GIT_COMMITTER_EMAIL", "committer@example.invalid"), ("GIT_COMMITTER_DATE", "1700000999 +0000"),
        ].iter().map(|(k, v)| (OsString::from(k), OsString::from(v))).collect();
        let out = raw_git(&self.repo.path, &args, &RawGitOpts { stdin: Some(message.as_bytes().to_vec()), env, cwd: None });
        Oid::parse(std::str::from_utf8(&out.stdout).unwrap().trim_end()).unwrap()
    }

    pub fn merge(&self, bytes: &[u8], first: &Oid, second: &Oid) -> Oid {
        let tree = self.tree(bytes, "100644");
        self.oid(&["-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid",
            "commit-tree", tree.as_str(), "-p", first.as_str(), "-p", second.as_str()], Some(b"merge\n"), false)
    }

    pub fn update(&self, name: &str, oid: &Oid) {
        self.run(&["update-ref", name, oid.as_str()], None, false);
    }

    pub fn checkout(&self, zone: &Oid, request: &Oid) {
        self.update(ZONE_REF, zone);
        self.update(REQUEST_REF, request);
        self.run(&["checkout", "--force", "request/zit"], None, false);
    }

    pub fn absorb(&self, base: &Oid, tree: &Oid) -> AbsorbAnswer {
        let common = self.repo.path.join(".git");
        match with_lock(&self.git, &common, &LockName::Join(ZONE.into()), ACTOR, &KillPidProbe, || {
            oplog::recover(&self.git, &common).map_err(JoinRunError::Oplog)?;
            join::absorb(&self.git, ZONE, REQUEST_REF, base, tree, &[PATH.into()], ACTOR)
        }) {
            Ok(answer) => answer,
            Err(error) => panic!("absorb caller: {error:?}"),
        }
    }
}
