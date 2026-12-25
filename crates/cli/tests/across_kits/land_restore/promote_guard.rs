// codechi:test rit
use super::guard_world::{no_signing, refs};
use super::support::{commit, git_out, tree};
use crate::support::{with_land_log, write_hook};
use gitio::Git;
use land::{
    guard_decide_with_packs, guard_install_chained, promote, read_guard_file, read_guard_packs, GuardHook, GuardVerdict,
};
use oplog::read_op_log;
use std::fs;
use std::path::PathBuf;
use testkit::{raw_git_output, RawGitOpts, TestRepo};
use wuji_system::System;
use wuji_types::{Oid, OpPhase, OpRecord};

const CANDIDATE: &str = "refs/heads/candidate";

fn protected() -> Vec<String> {
    vec!["candidate".into()]
}

struct World {
    repo: TestRepo,
    _elsewhere: TestRepo,
    git: Git,
    remote: Git,
    common: PathBuf,
    c1: Oid,
    c2: Oid,
}

impl World {
    fn new() -> Self {
        let repo = TestRepo::new().unwrap();
        let at = repo.path.as_path();
        let git = Git::new(at);
        no_signing(at);
        let base = commit(at, &tree(at, b"base"), &[], "base\n");
        let c1 = commit(at, &tree(at, b"one"), std::slice::from_ref(&base), "one\n");
        let c2 = commit(at, &tree(at, b"two"), std::slice::from_ref(&c1), "two\n");
        let elsewhere = TestRepo::new().unwrap();
        let bare = elsewhere.path.join("remote.git");
        git_out(&elsewhere.path, &["init", "--bare", "--object-format=sha1", bare.to_str().unwrap()], None);
        git_out(at, &["remote", "add", "origin", bare.to_str().unwrap()], None);
        for name in ["refs/heads/main", "refs/heads/integration"] {
            git_out(at, &["update-ref", name, base.as_str()], None);
        }
        for (name, oid) in [("main", &base), ("fixture-line", &c2)] {
            git_out(at, &["push", "origin", &format!("{oid}:refs/heads/{name}")], None);
        }
        guard_install_chained(&git, &System, &refs(), None, &protected()).unwrap();
        assert_eq!(read_guard_file(&git, &System).unwrap().unwrap().protected, protected());
        let common = git.common_dir().unwrap();
        for name in ["reference-transaction", "pre-push"] {
            assert!(common.join("hooks").join(name).is_file(), "{name} is not installed");
            let folder = common.display();
            write_hook(&common, name, format!(
                "#!/bin/sh\nprintf '== {name} %s\\n' \"$*\" >> '{folder}'/hook-runs\ncat >> '{folder}'/hook-runs\n\
                 case \"$1\" in preparing|committed|aborted) exit 0 ;; esac\n[ ! -e '{folder}'/refuse-hooks ]\n"
            ).as_bytes());
        }
        Self { repo, _elsewhere: elsewhere, git, remote: Git::new(bare), common, c1, c2 }
    }

    fn promote(&self, oid: &Oid) {
        with_land_log(&self.git, |log| {
            promote(&self.git, log, &refs(), &protected(), "candidate", oid.as_str(), "zit@host")
        }).unwrap();
    }

    fn records(&self) -> Vec<OpRecord> {
        read_op_log(&self.common).unwrap().records
    }

    fn inputs(&self) -> Vec<(GuardHook, String)> {
        let text = fs::read_to_string(self.common.join("hook-runs")).unwrap();
        text.split("== ").filter_map(|entry| {
            let (header, input) = entry.split_once('\n')?;
            if !input.lines().any(|line| line.split_whitespace().any(|word| word == CANDIDATE)) {
                return None;
            }
            let mut args = header.split_whitespace();
            let hook = match args.next()? {
                "reference-transaction" if args.next()? == "prepared" => {
                    GuardHook::ReferenceTransaction { state: "prepared".into() }
                }
                "pre-push" => GuardHook::PrePush { remote: args.next()?.into(), url: args.next()?.into(), push_urls: None },
                _ => return None,
            };
            Some((hook, input.into()))
        }).collect()
    }
}

#[test]
fn direct_moves_are_refused_and_promote_moves_are_allowed() {
    let world = World::new();
    world.promote(&world.c1);
    fs::write(world.common.join("hook-runs"), "").unwrap();
    fs::write(world.common.join("refuse-hooks"), "").unwrap();
    let raw = |args: &[&str]| raw_git_output(&world.repo.path, args, &RawGitOpts::default());
    raw(&["update-ref", CANDIDATE, world.c2.as_str()]);
    raw(&["push", "origin", &format!("{}:{CANDIDATE}", world.c2)]);
    assert_eq!(world.git.read_ref(CANDIDATE).unwrap(), Some(world.c1.clone()));
    assert_eq!(world.remote.read_ref(CANDIDATE).unwrap(), Some(world.c1.clone()));
    let captured = world.inputs();
    assert_eq!(captured.len(), 2, "{captured:?}");
    for (hook, input) in captured {
        let why = match &hook {
            GuardHook::ReferenceTransaction { .. } => "only Wuji moves refs/heads/candidate",
            GuardHook::PrePush { .. } => "only Wuji pushes refs/heads/candidate to origin",
        };
        let packs = read_guard_packs(&world.git, &System, &hook, &input, &refs(), &protected()).unwrap();
        assert_eq!(
            guard_decide_with_packs(&hook, &input, &refs(), &protected(), None, None, None, &[], &packs),
            GuardVerdict::Refuse {
                why: why.into(),
                owner: "whoever publishes this repository".into(),
                next: "move it forward with `ccwuji promote candidate <commit>`".into(),
            }
        );
    }
    fs::remove_file(world.common.join("refuse-hooks")).unwrap();
    fs::write(world.common.join("hook-runs"), "").unwrap();
    let before = world.records().len();
    world.promote(&world.c2);
    let records = world.records();
    let captured = world.inputs();
    assert_eq!(captured.len(), 2, "{captured:?}");
    for (hook, input) in captured {
        let kind = match &hook {
            GuardHook::ReferenceTransaction { .. } => "promote",
            GuardHook::PrePush { .. } => "promote-push",
        };
        let record = records[before..].iter().find(|r| r.kind == kind && r.phase == OpPhase::Intent).unwrap();
        let packs = read_guard_packs(&world.git, &System, &hook, &input, &refs(), &protected()).unwrap();
        assert_eq!(
            guard_decide_with_packs(&hook, &input, &refs(), &protected(), Some(&record.moves), None, None, &[], &packs),
            GuardVerdict::Allow
        );
    }
}
