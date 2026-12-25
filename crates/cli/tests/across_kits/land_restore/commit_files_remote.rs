// codechi:test rit
use super::publish_world::{publish, refs, World, ACTOR, INTEGRATION, MAIN};
use super::support::{require_publish_done, REQUIRE_NONE};
use crate::support::{raw, with_land_log, write, write_hook};
use gitio::Git;
use std::fs;
use wuji_api::{GitObjects, GitRefs, GitRepo};
use wuji_system::System;
use wuji_types::{CommitFilesAnswer, HookedCommitFilesCommitError, Oid, OpPhase, PublishAnswer};

const RECEIPT: &str = "validation/r.txt";

fn with_receipt() -> (World, Oid, Git) {
    let fx = World::new();
    let squash = fx.land(&fx.base);
    let git = Git::new(fx.git.repo().join("integration"));
    raw(&fx.git, &["worktree", "add", git.repo().to_str().unwrap(), "integration"]);
    write(git.repo(), RECEIPT, b"receipt\n");
    (fx, squash, git)
}

fn commit_receipt(git: &Git) -> Result<CommitFilesAnswer, HookedCommitFilesCommitError> {
    with_land_log(git, |log| {
        land::commit_files_with_commit_hooks(
            git, log, &snapshot::Snapshot::new(git, log, &System, &System), &System, &refs(), &[RECEIPT.into()],
            "receipt\n", ACTOR,
        )
    })
}

#[test]
fn named_commit_is_published_without_the_unnamed_edit() {
    let (fx, squash, git) = with_receipt();
    write(git.repo(), "a.txt", b"uncommitted\n");
    let before = oplog::read_op_log_in(oplog_files::Files::at(&fx.common).store()).unwrap().records;
    let CommitFilesAnswer::Committed { commit } = commit_receipt(&git).unwrap() else {
        panic!("named receipt must be committed");
    };
    assert_eq!(fx.git.read_ref(INTEGRATION).unwrap().unwrap(), commit);
    assert_eq!(fx.git.commit_info(&commit).unwrap().parents, vec![squash.clone()]);
    assert_eq!(raw(&git, &["ls-tree", "-r", "--name-only", commit.as_str()]), b"a.txt\ns.txt\nvalidation/r.txt\n");
    for (path, content) in [("a.txt", "base\n"), ("s.txt", "squash\n"), (RECEIPT, "receipt\n")] {
        assert_eq!(raw(&git, &["show", &format!("{commit}:{path}")]), content.as_bytes());
    }
    assert_eq!(fs::read(git.repo().join("a.txt")).unwrap(), b"uncommitted\n");
    let after = oplog::read_op_log_in(oplog_files::Files::at(&fx.common).store()).unwrap().records;
    assert_eq!(after.len(), before.len() + 2);
    let phases: Vec<_> = after.iter().filter(|r| r.kind == "land-commit-files").map(|r| r.phase).collect();
    assert_eq!(phases, [OpPhase::Intent, OpPhase::Done]);
    fx.assert_state(&squash, &fx.base, &commit);
    let outcome = require_publish_done(publish(&git, None, false, &REQUIRE_NONE).unwrap());
    assert_eq!(outcome.answer, PublishAnswer::Published { origin: commit.clone() });
    assert!(outcome.pushed);
    assert_eq!(fx.git.read_ref(MAIN).unwrap().unwrap(), commit);
    assert_eq!(fx.remote.read_ref(MAIN).unwrap(), Some(commit));
}

fn assert_hook_refuses(hook: &str, script: &[u8], code: i32, output_ok: fn(&str) -> bool) {
    let (fx, squash, git) = with_receipt();
    write(git.repo(), "a.txt", b"staged edit\n");
    raw(&git, &["add", "a.txt"]);
    write_hook(&fx.common, hook, script);
    let state = fx.common.join("wuji/landing.json");
    let log = oplog_files::oplog_path(&fx.common);
    let before = (fs::read(&state).unwrap(), fs::read(&log).unwrap());
    let index = raw(&git, &["ls-files", "--stage"]);
    let staged = raw(&git, &["diff", "--cached", "--name-only"]);
    assert_eq!(staged, b"a.txt\n");
    let answer = commit_receipt(&git);
    let Err(HookedCommitFilesCommitError::Refused(refusal)) = answer else { panic!("{hook}: {answer:?}") };
    assert_eq!(refusal.hook, hook);
    assert_eq!(refusal.code, code, "{hook}");
    assert!(output_ok(&refusal.output), "{hook}: {:?}", refusal.output);
    assert_eq!(fs::read(state).unwrap(), before.0, "{hook}");
    assert_eq!(fs::read(log).unwrap(), before.1, "{hook}");
    assert_eq!(fx.git.read_ref(INTEGRATION).unwrap(), Some(squash), "{hook}");
    assert_eq!(raw(&git, &["ls-files", "--stage"]), index, "{hook}");
    assert_eq!(raw(&git, &["diff", "--cached", "--name-only"]), staged, "{hook}");
}

#[test]
fn refusing_hooks_leave_landing_and_index_unchanged() {
    let script = b"#!/bin/sh\nprintf 'hook output\n'\nprintf 'hook error\n' >&2\nexit 3\n";
    for hook in ["pre-commit", "commit-msg"] {
        assert_hook_refuses(hook, script, 3, |output| output == "hook output\nhook error\n");
    }
}

#[cfg(unix)]
#[test]
fn a_killed_pre_commit_refuses_like_any_other() {
    assert_hook_refuses("pre-commit", b"#!/bin/sh\nkill -9 $$\n", 137, |output| {
        output.starts_with("error: ") && output.ends_with("/.git/hooks/pre-commit died of signal 9\n")
    });
}

#[test]
fn commit_msg_rewrite_becomes_the_committed_message() {
    let (fx, squash, git) = with_receipt();
    write_hook(&fx.common, "commit-msg", b"#!/bin/sh\nprintf 'rewritten by hook\n' > \"$1\"\n");
    let CommitFilesAnswer::Committed { commit } = commit_receipt(&git).unwrap() else {
        panic!("changed path must be committed");
    };
    assert_eq!(fx.git.read_ref(INTEGRATION).unwrap().unwrap(), commit);
    fx.assert_state(&squash, &fx.base, &commit);
    assert_eq!(git.commit_info(&commit).unwrap().message, "rewritten by hook\n");
}
