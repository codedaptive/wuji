use crate::plain_git::{commit, plain, set_identity, tree};
use crate::require_none::REQUIRE_NONE;
use gitio::{Git, Oid};
use join::Receipts;
use land::{
    land_batch_checked_settling, BatchLandAnswer, EvidenceChecked, HotfixRule, LandRefs, RecordEvidenceAnswer, Squash,
};
use oplog::ChangeId;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use testkit::TestRepo;

pub const ACTOR: &str = "zit@host";
pub const SQUASH_REF: &str = "refs/wuji/squash/land";
const ID: &str = "klmnopqrstuvwxyzklmnopqrstuvwxyz";
const BASE: [(&str, &str); 1] = [("a.txt", "base\n")];

pub fn refs() -> LandRefs {
    LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }
}

pub fn hotfix_rule() -> HotfixRule {
    HotfixRule { names: vec!["hotfix-proof".into()] }
}

pub fn record(git: &Git, name: &str, commit: &Oid) -> Oid {
    let answer = land::record_evidence(git, name, commit, ACTOR, "", None).unwrap();
    assert!(matches!(answer, RecordEvidenceAnswer::Recorded { .. }), "{answer:?}");
    git.read_ref(&format!("refs/wuji/evidence/{commit}/{name}")).unwrap().unwrap()
}

pub struct Fixture {
    pub repo: TestRepo,
    pub elsewhere: TestRepo,
    pub git: Git,
    pub remote: Git,
    pub common: PathBuf,
    pub base: Oid,
}

impl Fixture {
    pub fn new() -> Self {
        let repo = TestRepo::new().unwrap();
        let git = Git::new(&repo.path);
        set_identity(&repo.path);
        let base = commit(&git, &tree(&git, &BASE), &[], "base\n");
        let elsewhere = TestRepo::new().unwrap();
        let bare = elsewhere.path.join("remote.git");
        plain(&elsewhere.path, &["init", "--bare", "--object-format=sha1", bare.to_str().unwrap()], &[]);
        let remote = Git::new(&bare);
        let fx = Self { common: repo.path.join(".git"), repo, elsewhere, git, remote, base };
        fx.set_ref("refs/heads/main", &fx.base);
        fx.set_ref("refs/heads/integration", &fx.base);
        plain(&fx.repo.path, &["remote", "add", "origin", bare.to_str().unwrap()], &[]);
        plain(&fx.repo.path, &["push", "origin", "refs/heads/main:refs/heads/main"], &[]);
        fx
    }

    pub fn guard_origin(&self, config: &str) {
        let wuji = self.remote.repo.join("wuji");
        std::fs::create_dir_all(&wuji).unwrap();
        std::fs::write(wuji.join("guard.json"), r#"{"origin_branch":"main","integration_branch":"integration","remote":"origin"}"#).unwrap();
        std::fs::write(wuji.join("config.json"), config).unwrap();
    }

    pub fn set_ref(&self, name: &str, oid: &Oid) {
        plain(&self.repo.path, &["update-ref", name, oid.as_str()], &[]);
    }

    pub fn branch(&self, name: &str) -> Oid {
        self.git.read_ref(&format!("refs/heads/{name}")).unwrap().unwrap()
    }

    pub fn remote_main(&self) -> Oid {
        self.remote.read_ref("refs/heads/main").unwrap().unwrap()
    }

    pub fn hotfix(&self) -> Oid {
        self.hotfix_with_message("hotfix\n")
    }

    pub fn hotfix_with_message(&self, message: &str) -> Oid {
        commit(&self.git, &tree(&self.git, &[("a.txt", "base\n"), ("hotfix.txt", "fix\n")]),
            std::slice::from_ref(&self.base), message)
    }

    pub fn landed(&self) -> Squash {
        let squash = Squash {
            commit: commit(&self.git, &tree(&self.git, &[("a.txt", "base\n"), ("batch.txt", "batch\n")]),
                std::slice::from_ref(&self.base), &format!("batch\n\nWuji-Change-Id: {ID}\nWuji-Zone: land\nWuji-Request: r1\n")),
            change_id: ChangeId::parse(ID).unwrap(), source: self.base.clone(), requests: vec!["r1".into()],
        };
        self.set_ref(SQUASH_REF, &squash.commit);
        assert_eq!(land_batch_checked_settling(&self.git, &refs(), &squash, ACTOR, Some(&REQUIRE_NONE), &Receipts(&|_: &Path| false)).unwrap().answer,
            EvidenceChecked::Done(BatchLandAnswer::Landed { integration: squash.commit.clone() }));
        squash
    }

    pub fn someone_else_pushes_on(&self, parent: &Oid, files: &[(&str, &str)], branch: &str) -> Oid {
        let clone = self.elsewhere.path.join("other");
        let bare = self.remote.repo.to_str().unwrap();
        plain(&self.elsewhere.path, &["clone", "--quiet", bare, clone.to_str().unwrap()], &[]);
        let other = Git::new(&clone);
        let moved = commit(&other, &tree(&other, files), std::slice::from_ref(parent), "other\n");
        plain(&clone, &["push", "origin", &format!("{moved}:refs/heads/{branch}")], &[]);
        moved
    }

    pub fn install_pre_receive(&self, script: &str) {
        let hook = self.remote.repo.join("hooks").join("pre-receive");
        std::fs::write(&hook, script).unwrap();
        #[cfg(unix)]
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    pub fn landing(&self) -> Option<String> {
        std::fs::read_to_string(self.common.join("wuji/landing.json")).ok()
    }
}
