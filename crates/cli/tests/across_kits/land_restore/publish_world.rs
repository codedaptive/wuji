use super::support::{git_oid, require_evidence_done, REQUIRE_NONE};
use crate::support::{oid, raw, with_land_log};
use gitio::Git;
use land::{BatchLandAnswer, EvidenceRule, LandRefs, PublishJudged, PublishRecordedError, RecordEvidenceAnswer, Squash};
use std::{fs, path::PathBuf};
use testkit::{raw_git, RawGitOpts, TestRepo};
use wuji_system::System;
use wuji_types::{ChangeId, MarkedRecord, Oid, Receipts};

pub const ACTOR: &str = "zit@host";
pub const MAIN: &str = "refs/heads/main";
pub const INTEGRATION: &str = "refs/heads/integration";
pub const SQUASH_REF: &str = "refs/wuji/squash/land";
const ID: &str = "klmnopqrstuvwxyzklmnopqrstuvwxyz";
const DATE: &str = "2000-01-01T00:00:00+00:00";

pub fn refs() -> LandRefs {
    LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }
}

pub fn commit(git: &Git, parent: Option<&Oid>, extra: Option<(&str, &str)>, message: &str) -> Oid {
    let mut listing = String::new();
    for (name, text) in std::iter::once(("a.txt", "base\n")).chain(extra) {
        let blob = git_oid(&git.repo, &["hash-object", "-w", "--stdin"], Some(text.as_bytes()));
        listing.push_str(&format!("100644 blob {blob}\t{name}\n"));
    }
    let tree = git_oid(&git.repo, &["mktree"], Some(listing.as_bytes()));
    dated_commit(git, &tree, parent, message, DATE)
}

pub fn dated_commit(git: &Git, tree: &Oid, parent: Option<&Oid>, message: &str, date: &str) -> Oid {
    let mut args = vec!["commit-tree", tree.as_str()];
    if let Some(p) = parent { args.extend(["-p", p.as_str()]); }
    let env = [
        ("GIT_AUTHOR_NAME", "Zit"), ("GIT_AUTHOR_EMAIL", "zit@example.invalid"), ("GIT_AUTHOR_DATE", date),
        ("GIT_COMMITTER_NAME", "Zit"), ("GIT_COMMITTER_EMAIL", "zit@example.invalid"), ("GIT_COMMITTER_DATE", date),
    ].into_iter().map(|(k, v)| (k.into(), v.into())).collect();
    let opts = RawGitOpts { stdin: Some(message.as_bytes().to_vec()), env, ..Default::default() };
    oid(&raw_git(&git.repo, &args, &opts).stdout)
}

pub fn record(git: &Git, name: &str, commit: &Oid) -> (String, Oid) {
    let answer = with_land_log(git, |log| land::record_evidence(git, log, name, commit, ACTOR, "", None)).unwrap();
    let path = format!("refs/wuji/evidence/{commit}/{name}");
    assert_eq!(answer, RecordEvidenceAnswer::Recorded { refname: path.clone() });
    let evidence = git.read_ref(&path).unwrap().unwrap();
    (path, evidence)
}

pub fn publish(
    git: &Git, origin: Option<(&Git, &oplog::Log<'_, Git>)>, catch_up: bool, rule: &EvidenceRule,
) -> Result<PublishJudged, PublishRecordedError> {
    with_land_log(git, |log| {
        land::publish_with_push_judged_recorded(git, log, origin, &System, &refs(), ACTOR, true, catch_up, Some(rule))
    })
}

pub struct World {
    _repo: TestRepo,
    pub git: Git,
    pub remote: Git,
    pub common: PathBuf,
    pub base: Oid,
}

impl World {
    pub fn new() -> Self {
        let repo = TestRepo::new().unwrap();
        let git = Git::new(&repo.path);
        raw(&git, &["config", "commit.gpgsign", "false"]);
        let base = commit(&git, None, None, "base\n");
        let remote = Git::new(repo.path.join("remote.git"));
        let bare = remote.repo.to_str().unwrap();
        raw(&git, &["init", "--bare", "--object-format=sha1", "--initial-branch=main", bare]);
        for name in [MAIN, INTEGRATION] { raw(&git, &["update-ref", name, base.as_str()]); }
        raw(&git, &["remote", "add", "origin", bare]);
        raw(&git, &["push", "origin", "refs/heads/main:refs/heads/main"]);
        Self { common: git.common_dir().unwrap(), git, remote, base, _repo: repo }
    }

    pub fn land(&self, parent: &Oid) -> Oid {
        let git = &self.git;
        let message = format!("land: squash of r1\n\nWuji-Change-Id: {ID}\nWuji-Zone: land\nWuji-Request: r1\n");
        let squash = Squash {
            commit: commit(git, Some(parent), Some(("s.txt", "squash\n")), &message),
            change_id: ChangeId::parse(ID).unwrap(), source: parent.clone(), requests: vec!["r1".into()],
        };
        raw(git, &["update-ref", SQUASH_REF, squash.commit.as_str()]);
        let answer = with_land_log(git, |log| {
            land::land_batch_checked_settling(
                git, log, &join::Join::new(git, &System), &System, &refs(), &squash, ACTOR,
                Some(&REQUIRE_NONE), &Receipts(&|_| false),
            )
        }).unwrap();
        assert_eq!(require_evidence_done(answer), BatchLandAnswer::Landed { integration: squash.commit.clone() });
        squash.commit
    }

    pub fn other_push(&self, branch: &str) -> (Git, Oid) {
        let other = Git::new(self.git.repo.join("other"));
        raw(&self.git, &["clone", "-q", self.remote.repo.to_str().unwrap(), other.repo.to_str().unwrap()]);
        let moved = commit(&other, Some(&self.base), Some(("o.txt", "other\n")), "other\n");
        raw(&other, &["push", "origin", &format!("{moved}:refs/heads/{branch}")]);
        (other, moved)
    }

    pub fn assert_state(&self, squash: &Oid, origin: &Oid, integration: &Oid) {
        let text = format!(
            "{{\"change_id\":\"{ID}\",\"zone\":\"land\",\"squash\":\"{squash}\",\
             \"origin_at_start\":\"{origin}\",\"integration\":\"{integration}\"}}\n"
        );
        assert_eq!(fs::read_to_string(self.common.join("wuji/landing.json")).unwrap(), text);
    }

    pub fn pushes(&self) -> Vec<MarkedRecord> {
        oplog::read_marked_log(&self.common).unwrap().records.into_iter()
            .filter(|entry| entry.record.kind == "publish-push").collect()
    }

    #[cfg(unix)]
    pub fn guard(&self, evidence: &str) {
        let config = format!(r#"{{"origin_branch":"main","integration_branch":"integration","remote":"origin",
            "zones":{{}},"root_files":[],"build_dirs":[],"cap_bytes":1000000,"floor_bytes":0,
            "formatter":null,"evidence":{evidence}}}"#);
        crate::support::write(&self.remote.repo, "wuji/config.json", config.as_bytes());
        land::guard_install_chained(&self.remote, &System, &refs(), None, &[]).unwrap();
        let hook = self.remote.repo.join("hooks/reference-transaction");
        let installed = fs::read_to_string(&hook).unwrap();
        let bin = std::path::Path::new(env!("CARGO_BIN_EXE_ccwuji")).parent().unwrap();
        let dir = bin.to_str().unwrap().replace('\'', "'\\''");
        fs::write(hook, format!("#!/bin/sh\nexport PATH='{dir}':\"$PATH\"\n{installed}")).unwrap();
    }
}
