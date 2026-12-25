use gitio::Git;
use wuji_api::{GitRefs, GitRepo};
use crate::{json, support::{raw, Fixture, REQUEST}};

fn configured() -> (Fixture, Git) {
    let f = Fixture::new();
    let bare = f.root.join("cloud.git");
    raw(&f.git, &["init", "-q", "--bare", "--initial-branch=main", bare.to_str().unwrap()]);
    raw(&f.git, &["remote", "add", "cloud", bare.to_str().unwrap()]);
    json::read(f.command(f.git.repo(), &["--json", "--actor", "test", "init", "--", "--origin", "main", "--integration", "integration", "--remote", "origin", "--zone", "core=src,sub", "--root-file", "root.txt", "--checkpoint-remote", "cloud", "--replace"]).output().unwrap(), "init", 0);
    (f, Git::new(bare))
}

#[test]
fn save_push_hook_and_verification_outcomes() {
    let mut failures = Vec::new();
    for case in ["remote-hook", "local-hook", "check-mismatch"] {
        let result = std::panic::catch_unwind(|| {
            let (f, bare) = configured();
            let before = f.head();
            if case == "check-mismatch" {
                let other = f.commit(&before, &[("src/other", b"other\n")], "other\n");
                raw(&f.git, &["push", "cloud", &format!("{}:refs/heads/other", other.as_str())]);
                let hook = format!("#!/bin/sh\ngit update-ref {REQUEST} {}\n", other.as_str());
                crate::support::write_hook(bare.repo(), "post-receive", hook.as_bytes());
                let answer = f.report(&["--json", "save-push"], "save-push", 5, "check-mismatch");
                assert_eq!(answer.text("remote_commit"), other.as_str());
                assert_eq!(bare.read_ref(REQUEST).unwrap(), Some(other));
            } else {
                let common = if case == "remote-hook" { bare.repo() } else { f.common.as_path() };
                let name = if case == "remote-hook" { "pre-receive" } else { "pre-push" };
                crate::support::write_hook(common, name, b"#!/bin/sh\necho denied >&2\nexit 1\n");
                f.report(&["--json", "save-push"], "save-push", 3, "push-refused");
                assert_eq!(f.head(), before);
                assert_eq!(bare.read_ref(REQUEST).unwrap(), None);
            }
        });
        if result.is_err() { failures.push(case); }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}

#[test]
fn save_push_checkpoints_and_retries() {
    let mut failures = Vec::new();
    for case in ["first", "saved-repeat", "unsaved", "retry", "diverged", "rebased", "no-remote", "path-alone", "attempt", "undo"] {
        let result = std::panic::catch_unwind(|| {
            if case == "no-remote" || case == "path-alone" {
                let f = Fixture::new();
                f.write("src/file", b"unsaved\n");
                let head = f.head();
                let log = f.log();
                let (args, outcome) = if case == "no-remote" { (vec!["--json", "save-push", "save it"], "no-remote") } else { (vec!["--json", "save-push", "--path", "src/file"], "usage") };
                f.report(&args, "save-push", 2, outcome);
                assert_eq!(f.head(), head);
                assert_eq!(f.log(), log);
                return;
            }
            let (f, bare) = configured();
            let before = f.head();
            if case == "attempt" {
                let attempts = f.root.join("attempts");
                oplog::recover(&f.git, &f.common).unwrap();
                let files = oplog::Files::at(&f.common);
                let log = oplog::Log::new(&f.git, files.store());
                folders::make_attempts_waiting(&crate::support::setup(&f.git, &attempts), &log, "core", "task", &["src".into(), "sub".into()], 1,
                    wuji_types::LockWait { bound: std::time::Duration::ZERO, notify: &|_, _| {} }).unwrap();
                let path = attempts.join("try-1");
                crate::support::write(&path, "src/file", b"attempt work\n");
                let tip = f.git.read_ref("refs/heads/try/core/task/1").unwrap();
                let log_before = f.log();
                json::check(f.command(&path, &["--json", "save-push", "save attempt"]).output().unwrap(), "save-push", 3, "refused");
                assert_eq!(f.head(), before);
                assert_eq!(f.git.read_ref("refs/heads/try/core/task/1").unwrap(), tip);
                assert_eq!(f.log(), log_before);
                assert_eq!(bare.read_ref(REQUEST).unwrap(), None);
                return;
            }
            if case == "retry" {
                let missing = f.root.join("missing.git");
                raw(&f.git, &["remote", "set-url", "cloud", missing.to_str().unwrap()]);
                f.write("src/file", b"retry content\n");
                let failed = f.report(&["--json", "save-push", "save retry"], "save-push", 5, "remote-unreachable");
                let saved = f.head();
                assert_ne!(saved, before);
                assert_eq!(failed.text("commit"), saved.as_str());
                raw(&f.git, &["remote", "set-url", "cloud", bare.repo().to_str().unwrap()]);
                let retried = f.report(&["--json", "save-push"], "save-push", 0, "pushed");
                assert_eq!(retried.text("commit"), saved.as_str());
                assert_eq!(f.head(), saved);
                assert_eq!(bare.read_ref(REQUEST).unwrap(), Some(saved));
                return;
            }
            if case == "undo" {
                f.write("src/file", b"undo content\n");
                f.report(&["--json", "save", "save to undo"], "save", 0, "saved");
                let saved = f.head();
                assert_ne!(saved, before);
                f.report(&["--json", "save-push"], "save-push", 0, "pushed");
                f.report(&["--json", "undo"], "undo", 0, "undone");
                assert_eq!(f.head(), before);
                assert_eq!(std::fs::read(f.request.join("src/file")).unwrap(), b"undo content\n");
                assert_eq!(bare.read_ref(REQUEST).unwrap(), Some(saved.clone()));
                let next = f.report(&["--json", "save-push"], "save-push", 0, "pushed");
                let kept = format!("refs/wuji/checkpoints/core/task/{saved}");
                assert_eq!(next.strings("unsaved"), ["src/file"]);
                assert_eq!(next.text("kept"), kept);
                assert_eq!(bare.read_ref(&kept).unwrap(), Some(saved));
                assert_eq!(bare.read_ref(REQUEST).unwrap(), Some(before.clone()));
                return;
            }
            if case == "saved-repeat" || case == "rebased" {
                f.write("src/file", b"saved content\n");
                let answer = f.report(&["--json", "save-push", "save work"], "save-push", 0, "pushed");
                let saved = f.head();
                assert_ne!(saved, before);
                assert_eq!(answer.text("commit"), saved.as_str());
                assert_eq!(bare.read_ref(REQUEST).unwrap(), Some(saved.clone()));
                if case == "saved-repeat" {
                    let repeat = f.report(&["--json", "save-push"], "save-push", 0, "already-pushed");
                    assert_eq!(repeat.text("remote_commit"), saved.as_str());
                    assert_eq!(f.head(), saved);
                    return;
                }
                f.advance_zone(false);
                f.report(&["--json", "join"], "join", 0, "rebased");
                let rebased = f.head();
                assert_ne!(rebased, saved);
                let report = f.report(&["--json", "save-push"], "save-push", 0, "pushed");
                let kept = format!("refs/wuji/checkpoints/core/task/{saved}");
                assert_eq!(report.text("kept"), kept);
                assert_eq!(bare.read_ref(&kept).unwrap(), Some(saved));
                assert_eq!(bare.read_ref(REQUEST).unwrap(), Some(rebased));
                return;
            }
            if case == "unsaved" { f.write("src/file", b"unsaved\n"); }
            let first = f.report(&["--json", "save-push"], "save-push", 0, "pushed");
            assert_eq!(first.text("commit"), before.as_str());
            assert_eq!(first.text("ref"), REQUEST);
            assert_eq!(first.text("remote_commit"), before.as_str());
            assert_eq!(f.head(), before);
            assert_eq!(bare.read_ref(REQUEST).unwrap(), Some(before.clone()));
            if case == "unsaved" { assert_eq!(first.strings("unsaved"), ["src/file"]); }
            if case == "diverged" {
                let clone = f.root.join("other-clone");
                raw(&f.git, &["clone", "-q", "--no-checkout", bare.repo().to_str().unwrap(), clone.to_str().unwrap()]);
                crate::support::set_identity(&clone);
                let other_git = Git::new(clone.clone());
                raw(&other_git, &["checkout", "-q", "-b", "foreign", before.as_str()]);
                crate::support::write(&clone, "src/foreign", b"foreign\n");
                raw(&other_git, &["add", "src/foreign"]);
                raw(&other_git, &["commit", "-qm", "foreign"]);
                let other = other_git.rev_parse("HEAD").unwrap().unwrap();
                raw(&other_git, &["push", "origin", &format!("+HEAD:{REQUEST}")]);
                let answer = f.report(&["--json", "save-push"], "save-push", 3, "remote-diverged");
                assert_eq!(answer.text("remote_commit"), other.as_str());
                assert_eq!(bare.read_ref(REQUEST).unwrap(), Some(other));
            }
        });
        if result.is_err() { failures.push(case); }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}
