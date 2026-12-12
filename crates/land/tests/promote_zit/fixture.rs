use crate::plain_git::{commit, plain, set_identity, tree};
use gitio::{Git, Oid};
use land::{guard_install_chained, promote, read_guard_file, LandRefs, PromoteError, Promoted};
use oplog::{read_op_log, OpRecord};
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use testkit::TestRepo;

pub const CANDIDATE: &str = "refs/heads/candidate";
pub const ACTOR: &str = "zit@host";

pub fn refs() -> LandRefs {
    LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }
}

pub fn protected() -> Vec<String> {
    vec!["candidate".into()]
}

pub struct Fixture {
    pub repo: TestRepo,
    pub _elsewhere: TestRepo,
    pub git: Git,
    pub remote: Git,
    pub common: PathBuf,
    pub base: Oid,
    pub c1: Oid,
    pub c2: Oid,
    pub side: Oid,
}

impl Fixture {
    pub fn new() -> Self {
        let repo = TestRepo::new().unwrap();
        let git = Git::new(&repo.path);
        set_identity(&repo.path);
        let base = commit(&git, &tree(&git, &[("a", "base")]), &[], "base\n");
        let c1 = commit(&git, &tree(&git, &[("a", "one")]), std::slice::from_ref(&base), "one\n");
        let c2 = commit(&git, &tree(&git, &[("a", "two")]), std::slice::from_ref(&c1), "two\n");
        let side = commit(&git, &tree(&git, &[("a", "side")]), std::slice::from_ref(&base), "side\n");
        let elsewhere = TestRepo::new().unwrap();
        let bare = elsewhere.path.join("remote.git");
        plain(&elsewhere.path, &["init", "--bare", "--object-format=sha1", bare.to_str().unwrap()], &[]);
        let remote = Git::new(&bare);
        plain(&repo.path, &["remote", "add", "origin", bare.to_str().unwrap()], &[]);
        for (name, oid) in [("main", &base), ("integration", &base)] {
            plain(&repo.path, &["update-ref", &format!("refs/heads/{name}"), oid.as_str()], &[]);
        }
        for (name, oid) in [("main", &base), ("fixture-line", &c2), ("fixture-side", &side)] {
            plain(&repo.path, &["push", "origin", &format!("{oid}:refs/heads/{name}")], &[]);
        }
        guard_install_chained(&git, &refs(), None, &protected()).unwrap();
        assert_eq!(read_guard_file(&git).unwrap().unwrap().protected, protected());
        let common = git.common_dir().unwrap();
        let hooks = git.hooks_path().unwrap();
        for name in ["reference-transaction", "pre-push"] {
            let hook = hooks.join(name);
            let script = format!("#!/bin/sh\nprintf '== {name} %s\\n' \"$*\" >> '{}'/hook-runs\ncat >> '{}'/hook-runs\ncase \"$1\" in preparing|committed|aborted) exit 0 ;; esac\n[ ! -e '{}'/refuse-hooks ]\n", common.display(), common.display(), common.display());
            std::fs::write(&hook, script).unwrap();
            std::fs::set_permissions(hook, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        Self { repo, _elsewhere: elsewhere, git, remote, common, base, c1, c2, side }
    }

    pub fn promote(&self, oid: &Oid) -> Result<Promoted, PromoteError> {
        promote(&self.git, &refs(), &protected(), "candidate", oid.as_str(), ACTOR)
    }

    pub fn local(&self) -> Option<Oid> {
        self.git.read_ref(CANDIDATE).unwrap()
    }

    pub fn remote_tip(&self) -> Option<Oid> {
        self.remote.read_ref(CANDIDATE).unwrap()
    }

    pub fn set_remote(&self, oid: &Oid) {
        plain(&self.remote.repo, &["update-ref", CANDIDATE, oid.as_str()], &[]);
    }

    pub fn records(&self) -> Vec<OpRecord> {
        read_op_log(&self.common).unwrap().records
    }
}
