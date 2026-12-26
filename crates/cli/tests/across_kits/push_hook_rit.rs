// codechi:test rit
use crate::json::{check, Report};
use crate::support::{raw, write_hook, Fixture, CHILD_ENV};
use gitio::Git;
use std::{ffi::OsString, fs, path::Path, process::Command};
use testkit::{path_with_first, real_git};
use wuji_api::{GitRefs, GitRepo};
use wuji_types::{Oid, OpPhase};

const BRANCH: &str = "refs/heads/main";
const LOCAL_INPUT: &str = "push-hook-local-input";
const REMOTE_INPUT: &str = "push-hook-remote-input";

struct PushHooks {
    fixture: Fixture,
    remote: Git,
    tip: Oid,
    path: OsString,
}

impl PushHooks {
    fn new(local_refuses: bool) -> Self {
        let fixture = Fixture::plain();
        let remote_path = fixture.root.join("origin.git");
        raw(&fixture.git, &["init", "--bare", "--initial-branch=main", remote_path.to_str().unwrap()]);
        raw(&fixture.git, &["remote", "add", "origin", remote_path.to_str().unwrap()]);
        raw(&fixture.git, &["push", "origin", &format!("{}:{BRANCH}", fixture.base)]);
        let tip = fixture.commit(&fixture.base, &[("src/file", b"published through real hooks\n")], "hook work\n");
        raw(&fixture.git, &["update-ref", BRANCH, tip.as_str(), fixture.base.as_str()]);
        let body: &[u8] = if local_refuses {
            b"#!/bin/sh\ncat > push-hook-local-input\nprintf 'push-hook-local-refusal\\n' >&2\nexit 7\n"
        } else {
            b"#!/bin/sh\ncat > push-hook-local-input\nexit 0\n"
        };
        write_hook(fixture.git.repo(), "pre-push", body);
        let path = path_with_first(Path::new(env!("CARGO_BIN_EXE_ccwuji")).parent().unwrap());
        let hooks = Self { fixture, remote: Git::new(remote_path), tip, path };
        hooks.app(&["guard", "install", "--chain", "hooks"], "guard", 0, "installed");
        hooks
    }

    fn app(&self, args: &[&str], verb: &str, exit: i32, outcome: &str) -> Report {
        let output = self.fixture.command(self.fixture.git.repo(), &["--json", "--actor", "push-hook-test"])
            .args(args).env("PATH", &self.path).output().unwrap();
        check(output, verb, exit, outcome)
    }

    fn push(&self, exit: i32, outcome: &str) -> Report {
        self.app(&["push", "main", "--remote", "origin"], "push", exit, outcome)
    }

    fn heads(&self) -> Vec<u8> {
        raw(&self.fixture.git, &["for-each-ref", "--format=%(refname) %(objectname)", "refs/heads/"])
    }

    fn assert_local_hook_input(&self) {
        let input = fs::read_to_string(self.fixture.git.repo().join(LOCAL_INPUT)).unwrap();
        let words: Vec<_> = input.split_whitespace().collect();
        assert_eq!(words.len(), 4, "{input}");
        assert_eq!(words[1], self.tip.as_str());
        assert_eq!(words[2], BRANCH);
        assert_eq!(words[3], self.fixture.base.as_str());
    }

    fn assert_refused_refs(&self, heads: &[u8]) {
        assert_eq!(self.heads(), heads);
        assert_eq!(self.remote.read_ref(BRANCH).unwrap(), Some(self.fixture.base.clone()));
    }
}

#[test]
fn push_remote_hook_refusal_crosses_cli_guard_and_land() {
    let hooks = PushHooks::new(false);
    write_hook(hooks.remote.repo(), "pre-receive",
        b"#!/bin/sh\ncat > push-hook-remote-input\nprintf 'push-hook-remote-refusal\\n' >&2\nexit 7\n");
    let heads = hooks.heads();
    let report = hooks.push(3, "push-refused");
    assert_eq!(report.text("owner"), "whoever runs origin");
    assert_eq!(report.text("reason"), "a hook on the remote refused it");
    hooks.assert_local_hook_input();
    assert_eq!(fs::read_to_string(hooks.remote.repo().join(REMOTE_INPUT)).unwrap(),
        format!("{} {} {BRANCH}\n", hooks.fixture.base, hooks.tip));
    hooks.assert_refused_refs(&heads);
}

#[test]
fn push_local_hook_refusal_crosses_cli_guard_and_land() {
    let hooks = PushHooks::new(true);
    write_hook(hooks.remote.repo(), "pre-receive", b"#!/bin/sh\ncat > push-hook-remote-input\nexit 0\n");
    let heads = hooks.heads();
    let report = hooks.push(3, "push-refused");
    assert_eq!(report.text("owner"), "whoever maintains the pre-push hook");
    assert!(report.text("reason").contains("push-hook-local-refusal"), "{report:?}");
    hooks.assert_local_hook_input();
    assert!(!hooks.remote.repo().join(REMOTE_INPUT).exists());
    hooks.assert_refused_refs(&heads);
}

#[test]
fn push_open_intent_authorizes_the_installed_guard() {
    let hooks = PushHooks::new(false);
    let heads = hooks.heads();
    let output = Command::new(real_git()).current_dir(hooks.fixture.git.repo())
        .env_clear().envs(CHILD_ENV).env("PATH", &hooks.path)
        .env("HOME", &hooks.fixture.root).env("USERPROFILE", &hooks.fixture.root)
        .env("TMPDIR", &hooks.fixture.tmp.0).env("TMP", &hooks.fixture.tmp.0).env("TEMP", &hooks.fixture.tmp.0)
        .args(["push", "origin", &format!("{}:{BRANCH}", hooks.tip)]).output().unwrap();
    assert!(!output.status.success(), "an unlabelled push must be refused: {output:?}");
    let refusal = format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    assert!(refusal.contains("only Wuji pushes refs/heads/main to origin"), "{output:?}");
    assert!(!hooks.fixture.git.repo().join(LOCAL_INPUT).exists());
    hooks.assert_refused_refs(&heads);

    let report = hooks.push(0, "pushed");
    assert_eq!(report.text("commit"), hooks.tip.as_str());
    assert_eq!(report.text("remote_commit"), hooks.tip.as_str());
    assert!(report.is_null("reason"));
    hooks.assert_local_hook_input();
    assert_eq!(hooks.remote.read_ref(BRANCH).unwrap(), Some(hooks.tip.clone()));
    assert_eq!(hooks.heads(), heads);
    let records: Vec<_> = hooks.fixture.records().into_iter().filter(|record| record.kind == "push").collect();
    assert_eq!(records.len(), 2, "{records:?}");
    assert_eq!(records[0].phase, OpPhase::Intent);
    assert_eq!(records[1].phase, OpPhase::Done);
    for record in records {
        assert_eq!(record.actor, "push-hook-test");
        assert_eq!(record.moves.len(), 1);
        assert_eq!(record.moves[0].refname, BRANCH);
        assert_eq!(record.moves[0].old, Some(hooks.fixture.base.clone()));
        assert_eq!(record.moves[0].new, hooks.tip);
    }
}
