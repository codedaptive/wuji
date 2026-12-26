// codechi:test rit
use std::fs;
use std::process::{Command, Stdio};
use crate::support::{with_store, CHILD_ENV};
use super::set_aside_support::{git, stdout, Fixture};
use crate::json::{self, Value};
use wuji_api::{GitFolder, GitRefs, GitRepo};

const BRANCH: &str = "refs/heads/req/core/task";

fn snap() -> String { wuji_types::snap_ref("core", "task").unwrap() }

fn drop_case(unsaved: bool, gone: bool, flag_first: bool) {
    let f = Fixture::new(false);
    fs::write(f.request.join("src/file"), b"saved work\n").unwrap();
    json::check(f.run(&f.request, &["save", "Save work"]), "save", 0, "saved");
    let tip = f.git.read_ref(BRANCH).unwrap().unwrap();
    if unsaved { fs::write(f.request.join("src/file"), b"unsaved work\n").unwrap(); }
    if gone { fs::remove_dir_all(&f.request).unwrap(); }
    let path = f.request.to_str().unwrap();
    let args = if flag_first { ["folder", "remove", "--drop", path] } else { ["folder", "remove", path, "--drop"] };
    let out = f.run(&f.repo.path, &args);
    let report = json::check(out, "folder", 0, "dropped");
    let listed = f.git.repo().canonicalize().unwrap().join("request-folder");
    assert_eq!(report.text("path"), listed.to_str().unwrap());
    assert_eq!(report.text("zone"), "core");
    assert_eq!(report.text("request"), "task");
    assert_eq!(report.text("presence"), if gone { "gone" } else { "present" });
    assert!(report.is_null("set_aside_left"));
    let fields = report.object("dropped");
    let field = |key: &str| &fields.iter().find(|(k, _)| k == key).unwrap().1;
    let Value::Text(root) = field("ref") else { panic!("missing dropped ref") };
    let op = root.strip_prefix("refs/wuji/dropped/core/task/").unwrap();
    assert!(!op.is_empty() && !op.contains('/'));
    let branch = format!("{root}/branch");
    assert_eq!(field("branch"), &Value::Text(branch.clone()));
    let snapshot = format!("{root}/snapshot");
    assert_eq!(field("snapshot"), &if unsaved { Value::Text(snapshot.clone()) } else { Value::Null });
    let what = if unsaved { "branch, snapshot" } else { "branch" };
    assert_eq!(report.strings("lines")[0], format!("dropped core/task: its folder is removed and its work kept at {root}/ ({what})"));
    assert_eq!(f.git.read_ref(&branch).unwrap(), Some(tip));
    if unsaved {
        let commit = f.git.read_ref(&snapshot).unwrap().unwrap();
        let file = testkit::raw_git(&f.repo.path, &["show", &format!("{commit}:src/file")], &testkit::RawGitOpts::default());
        assert_eq!(file.stdout, b"unsaved work\n");
    }
    assert_eq!(f.git.read_ref(BRANCH).unwrap(), None);
    assert_eq!(f.git.read_ref(&snap()).unwrap(), None);
    assert!(!f.git.worktree_list().unwrap().iter().any(|w| w.branch.as_deref() == Some(BRANCH)));
    f.assert_clean(&f.request);
}

#[test]
fn drop_unjoined_saved_path_first() { drop_case(false, false, false); }
#[test]
fn drop_unjoined_unsaved_flag_first() { drop_case(true, false, true); }
#[test]
fn drop_unjoined_gone() { drop_case(false, true, false); }

#[test]
fn remove_drop_set_aside_lock_held_ends_nothing_set_aside() {
    let f = Fixture::new(false);
    fs::write(f.request.join("src/file"), b"unsaved work\n").unwrap();
    let request_tip = f.git.read_ref(BRANCH).unwrap();
    let snapshot_before = f.git.read_ref(&snap()).unwrap();
    let holder = wuji_types::LockRecord {
        pid: std::process::id(),
        host: oplog_files::host_name().unwrap(),
        key: "remove-drop-set-aside-holder".into(),
        start: None,
        since: 456,
    };
    let held = with_store(&f.common, |store| {
        oplog::acquire_lock_in(store, &wuji_types::LockName::Folders, &holder)
    }).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_ccwuji"));
    command
        .current_dir(&f.repo.path)
        .env_clear()
        .envs(CHILD_ENV)
        .env("PATH", std::env::var_os("PATH").unwrap())
        .env("HOME", &f.repo.path)
        .env("USERPROFILE", &f.repo.path)
        .env("TMPDIR", &f.tmp.0)
        .env("TMP", &f.tmp.0)
        .env("TEMP", &f.tmp.0)
        .env("CODETEAM_SESSION", "set-aside-test")
        .env("WUJI_FOLDERS_WAIT_SECS", "0")
        .stdin(Stdio::null())
        .args(["--json", "--actor", "harness", "folder", "remove", f.request.to_str().unwrap(), "--drop"]);
    let report = json::check(command.output().unwrap(), "folder", 4, "busy");
    let lines = report.strings("lines");
    assert_eq!(lines[0], "the snapshot ref moved as the work was saved first");
    assert!(lines.last().unwrap().ends_with("; nothing set aside"), "{lines:?}");
    assert!(lines.iter().all(|line| !line.ends_with("; nothing ran") && !line.ends_with("; nothing changed")), "{lines:?}");
    assert!(!lines.iter().any(|line| line == "nothing else changed"), "{lines:?}");
    assert_eq!(report.text("owner"), format!("pid {} on {}", holder.pid, holder.host));
    assert_eq!(report.text("next"), "repeat the same command later");
    assert_eq!(report.number("holder_pid"), u64::from(holder.pid));
    assert_eq!(report.text("holder_host"), holder.host);
    assert_eq!(report.text("holder_key"), holder.key);
    assert_eq!(report.number("since"), holder.since);
    assert!(f.request.exists());
    assert_eq!(fs::read(f.request.join("src/file")).unwrap(), b"unsaved work\n");
    assert_eq!(f.git.read_ref(BRANCH).unwrap(), request_tip);
    assert_ne!(f.git.read_ref(&snap()).unwrap(), snapshot_before);
    assert!(f.git.list_refs("refs/wuji/dropped/").unwrap().is_empty());
    crate::support::release_held_lock(&held).unwrap();
}

#[test]
fn remove_drop_folder_id_lock_held_ends_nothing_set_aside() {
    let f = Fixture::new(false);
    fs::write(f.request.join("src/file"), b"unsaved work\n").unwrap();
    let request_tip = f.git.read_ref(BRANCH).unwrap();
    let snapshot_before = f.git.read_ref(&snap()).unwrap();
    let admin_dir = f
        .git
        .worktree_list()
        .unwrap()
        .into_iter()
        .find(|entry| entry.branch.as_deref() == Some(BRANCH))
        .and_then(|entry| entry.admin_dir)
        .unwrap();
    let id = admin_dir.file_name().and_then(|name| name.to_str()).unwrap();
    assert!(!id.is_empty());
    assert!(id.len() <= 100);
    assert!(!matches!(id, "." | ".."));
    assert!(id.chars().all(|c| c.is_ascii() && !c.is_ascii_control() && !matches!(c, '/' | '\\')));
    let holder = wuji_types::LockRecord {
        pid: std::process::id(),
        host: oplog_files::host_name().unwrap(),
        key: "remove-drop-folder-id-holder".into(),
        start: None,
        since: 456,
    };
    let held = with_store(&f.common, |store| {
        oplog::acquire_lock_in(store, &wuji_types::LockName::Folder(id.to_owned()), &holder)
    }).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_ccwuji"));
    command
        .current_dir(&f.repo.path)
        .env_clear()
        .envs(CHILD_ENV)
        .env("PATH", std::env::var_os("PATH").unwrap())
        .env("HOME", &f.repo.path)
        .env("USERPROFILE", &f.repo.path)
        .env("TMPDIR", &f.tmp.0)
        .env("TMP", &f.tmp.0)
        .env("TEMP", &f.tmp.0)
        .env("CODETEAM_SESSION", "set-aside-test")
        .env("WUJI_FOLDERS_WAIT_SECS", "0")
        .stdin(Stdio::null())
        .args(["--json", "--actor", "harness", "folder", "remove", f.request.to_str().unwrap(), "--drop"]);
    let report = json::check(command.output().unwrap(), "folder", 4, "busy");
    let lines = report.strings("lines");
    assert_eq!(lines[0], "the snapshot ref moved as the work was saved first");
    assert!(lines.last().unwrap().ends_with("; nothing set aside"), "{lines:?}");
    assert!(lines.iter().all(|line| !line.ends_with("; nothing ran") && !line.ends_with("; nothing changed")), "{lines:?}");
    assert!(!lines.iter().any(|line| line == "nothing else changed"), "{lines:?}");
    assert_eq!(report.text("owner"), format!("pid {} on {}", holder.pid, holder.host));
    assert_eq!(report.text("next"), "repeat the same command later");
    assert_eq!(report.number("holder_pid"), u64::from(holder.pid));
    assert_eq!(report.text("holder_host"), holder.host);
    assert_eq!(report.text("holder_key"), holder.key);
    assert_eq!(report.number("since"), holder.since);
    assert!(f.request.exists());
    assert_eq!(fs::read(f.request.join("src/file")).unwrap(), b"unsaved work\n");
    assert_eq!(f.git.read_ref(BRANCH).unwrap(), request_tip);
    assert_ne!(f.git.read_ref(&snap()).unwrap(), snapshot_before);
    assert!(f.git.list_refs("refs/wuji/dropped/").unwrap().is_empty());
    crate::support::release_held_lock(&held).unwrap();
}

#[test]
fn drop_gone_differing_snapshot_keeps_it() {
    for joined in [true, false] {
        let f = Fixture::new(false);
        if !joined {
            fs::write(f.request.join("src/file"), b"saved work\n").unwrap();
            json::check(f.run(&f.request, &["save", "Save work"]), "save", 0, "saved");
        }
        let tip = f.git.read_ref(BRANCH).unwrap().unwrap();
        fs::write(f.request.join("src/file"), b"unsnapshotted work\n").unwrap();
        json::check(f.run(&f.request, &["snapshot"]), "snapshot", 0, "snapshotted");
        fs::remove_dir_all(&f.request).unwrap();
        let report = json::check(
            f.run(&f.repo.path, &["folder", "remove", f.request.to_str().unwrap(), "--drop"]),
            "folder", 0, "dropped",
        );
        assert_eq!(report.text("presence"), "gone", "joined={joined}");
        let fields = report.object("dropped");
        let field = |key: &str| &fields.iter().find(|(k, _)| k == key).unwrap().1;
        let Value::Text(root) = field("ref") else { panic!("missing dropped ref, joined={joined}") };
        let op = root.strip_prefix("refs/wuji/dropped/core/task/").unwrap();
        assert!(!op.is_empty() && !op.contains('/'));
        let snapshot = format!("{root}/snapshot");
        assert_eq!(field("snapshot"), &Value::Text(snapshot.clone()), "joined={joined}");
        let branch = format!("{root}/branch");
        let expected_branch = if joined { Value::Null } else { Value::Text(branch.clone()) };
        assert_eq!(field("branch"), &expected_branch, "joined={joined}");
        let what = if joined { "snapshot" } else { "branch, snapshot" };
        assert_eq!(report.strings("lines")[0], format!("dropped core/task: its folder is removed and its work kept at {root}/ ({what})"));
        assert_eq!(f.git.read_ref(&branch).unwrap(), if joined { None } else { Some(tip) });
        let commit = f.git.read_ref(&snapshot).unwrap().unwrap();
        let file = testkit::raw_git(&f.repo.path, &["show", &format!("{commit}:src/file")], &testkit::RawGitOpts::default());
        assert_eq!(file.stdout, b"unsnapshotted work\n");
        assert_eq!(f.git.read_ref(BRANCH).unwrap(), None);
        assert_eq!(f.git.read_ref(&snap()).unwrap(), None);
        f.assert_clean(&f.request);
    }
}

#[test]
fn drop_joined_saved_matches_remove() {
    let f = Fixture::new(false);
    let out = f.run(&f.repo.path, &["folder", "remove", f.request.to_str().unwrap(), "--drop"]);
    assert!(!stdout(&out).contains("\"dropped\":"));
    let report = json::check(out, "folder", 0, "removed");
    assert_eq!(report.text("presence"), "present");
    assert!(f.git.list_refs("refs/wuji/dropped/").unwrap().is_empty());
    assert_eq!(f.git.read_ref(BRANCH).unwrap(), None);
    assert_eq!(f.git.read_ref(&snap()).unwrap(), None);
    f.assert_clean(&f.request);
}

#[test]
fn drop_joined_unsaved_keeps_snapshot() {
    let f = Fixture::new(false);
    fs::write(f.request.join("src/file"), b"unsaved work\n").unwrap();
    let out = f.run(&f.repo.path, &["folder", "remove", f.request.to_str().unwrap(), "--drop"]);
    let report = json::check(out, "folder", 0, "dropped");
    let fields = report.object("dropped");
    let field = |key: &str| &fields.iter().find(|(k, _)| k == key).unwrap().1;
    let Value::Text(root) = field("ref") else { panic!("missing dropped ref") };
    assert!(root.starts_with("refs/wuji/dropped/core/task/"));
    assert_eq!(report.strings("lines")[0], format!("dropped core/task: its folder is removed and its work kept at {root}/ (snapshot)"));
    assert_eq!(field("branch"), &Value::Null);
    let snapshot = format!("{root}/snapshot");
    assert_eq!(field("snapshot"), &Value::Text(snapshot.clone()));
    let commit = f.git.read_ref(&snapshot).unwrap().unwrap();
    let file = testkit::raw_git(&f.repo.path, &["show", &format!("{commit}:src/file")], &testkit::RawGitOpts::default());
    assert_eq!(file.stdout, b"unsaved work\n");
    assert_eq!(f.git.read_ref(BRANCH).unwrap(), None);
    assert_eq!(f.git.read_ref(&snap()).unwrap(), None);
    assert_eq!(f.git.read_ref(&format!("{root}/branch")).unwrap(), None);
    f.assert_clean(&f.request);
}

#[test]
fn drop_attempts_remaining_does_not_snapshot() {
    let f = Fixture::new(false);
    f.attempts();
    let tip = f.git.read_ref(BRANCH).unwrap();
    let before = f.git.read_ref(&snap()).unwrap();
    fs::write(f.request.join("src/file"), b"unsaved\n").unwrap();
    let report = json::check(f.run(&f.repo.path, &["folder", "remove", f.request.to_str().unwrap(), "--drop"]), "folder", 3, "refused");
    assert!(report.text("next").contains("ccwuji folder keep"));
    assert!(report.text("next").contains("ccwuji folder drop"));
    assert_eq!(f.git.read_ref(BRANCH).unwrap(), tip);
    assert_eq!(f.git.read_ref(&snap()).unwrap(), before);
    assert_eq!(fs::read(f.request.join("src/file")).unwrap(), b"unsaved\n");
    assert!(f.tries.join("try-1").exists());
    assert!(f.git.list_refs("refs/wuji/dropped/").unwrap().is_empty());
}

#[test]
fn drop_zone_folder_refused() {
    let f = Fixture::new(false);
    let zone = f.repo.path.join("zone-folder");
    json::check(f.run(&f.repo.path, &["folder", "zone", "core", zone.to_str().unwrap()]), "folder", 0, "made");
    let before = f.git.read_ref("refs/heads/zone/core").unwrap();
    let snapshot = f.git.read_ref(&snap()).unwrap();
    let tip = f.git.read_ref(BRANCH).unwrap();
    json::check(f.run(&f.repo.path, &["folder", "remove", zone.to_str().unwrap(), "--drop"]), "folder", 3, "refused");
    assert!(zone.exists());
    assert_eq!(f.git.read_ref("refs/heads/zone/core").unwrap(), before);
    assert_eq!(f.git.read_ref(BRANCH).unwrap(), tip);
    assert_eq!(f.git.read_ref(&snap()).unwrap(), snapshot);
    assert!(f.git.list_refs("refs/wuji/dropped/").unwrap().is_empty());
}

#[test]
fn drop_duplicate_flag_is_usage() {
    let f = Fixture::new(false);
    let tip = f.git.read_ref(BRANCH).unwrap();
    let snapshot = f.git.read_ref(&snap()).unwrap();
    json::check(f.run(&f.repo.path, &["folder", "remove", "--drop", f.request.to_str().unwrap(), "--drop"]), "folder", 2, "usage");
    assert!(f.request.exists());
    assert_eq!(f.git.read_ref(BRANCH).unwrap(), tip);
    assert_eq!(f.git.read_ref(&snap()).unwrap(), snapshot);
    assert!(f.git.list_refs("refs/wuji/dropped/").unwrap().is_empty());
}

#[test]
fn drop_snapshot_cap_refuses_before_snapshot() {
    let f = Fixture::with_cap(false, 16);
    fs::write(f.request.join("src/file"), b"saved work\n").unwrap();
    json::check(f.run(&f.request, &["save", "Save work"]), "save", 0, "saved");
    let tip = f.git.read_ref(BRANCH).unwrap().unwrap();
    assert_ne!(Some(tip.clone()), f.git.read_ref("refs/heads/zone/core").unwrap());
    git(&f.repo.path, &["update-ref", "-d", &snap()]);
    fs::write(f.request.join("src/oversized"), b"0123456789abcdefX").unwrap();
    let report = json::check(f.run(&f.repo.path, &["folder", "remove", f.request.to_str().unwrap(), "--drop"]), "folder", 3, "refused");
    let lines = report.lines();
    assert!(lines.contains("src/oversized"), "{lines}");
    assert!(lines.contains("of 16 bytes"), "{lines}");
    assert_eq!(f.git.read_ref(BRANCH).unwrap(), Some(tip));
    assert_eq!(f.git.read_ref(&snap()).unwrap(), None);
    assert_eq!(fs::read(f.request.join("src/oversized")).unwrap(), b"0123456789abcdefX");
    assert!(f.git.list_refs("refs/wuji/dropped/").unwrap().is_empty());
}

#[test]
fn drop_attempt_folder_refused_without_changes() {
    let f = Fixture::new(false);
    f.attempts();
    let attempt = f.tries.join("try-1");
    let branch = "refs/heads/try/core/task/1";
    let tip = f.git.read_ref(branch).unwrap();
    let request_tip = f.git.read_ref(BRANCH).unwrap();
    let snapshot = f.git.read_ref(&snap()).unwrap();
    let bytes = fs::read(attempt.join("src/file")).unwrap();
    json::check(f.run(&f.repo.path, &["folder", "remove", attempt.to_str().unwrap(), "--drop"]), "folder", 3, "refused");
    assert_eq!(f.git.read_ref(branch).unwrap(), tip);
    assert_eq!(f.git.read_ref(BRANCH).unwrap(), request_tip);
    assert_eq!(f.git.read_ref(&snap()).unwrap(), snapshot);
    assert_eq!(fs::read(attempt.join("src/file")).unwrap(), bytes);
    assert!(f.git.list_refs("refs/wuji/dropped/").unwrap().is_empty());
}

#[test]
fn drop_missing_request_branch_refused() {
    let f = Fixture::new(false);
    let snapshot = f.git.read_ref(&snap()).unwrap();
    git(&f.repo.path, &["update-ref", "-d", BRANCH]);
    let report = json::check(f.run(&f.repo.path, &["folder", "remove", f.request.to_str().unwrap(), "--drop"]), "folder", 3, "refused");
    assert!(report.strings("lines").contains(&format!("the branch {BRANCH} does not exist")));
    assert!(f.request.exists());
    assert_eq!(f.git.read_ref(BRANCH).unwrap(), None);
    assert_eq!(f.git.read_ref(&snap()).unwrap(), snapshot);
    assert!(f.git.list_refs("refs/wuji/dropped/").unwrap().is_empty());
}

#[cfg(unix)]
#[test]
fn drop_partly_removed_folder_does_not_say_nothing_else_changed() {
    use std::os::unix::fs::PermissionsExt;
    let f = Fixture::new(false);
    let parent = f.repo.path.join("partial");
    fs::create_dir(&parent).unwrap();
    let request = parent.join("other");
    json::check(f.run(&f.repo.path, &["folder", "request", "core", "other", request.to_str().unwrap(), "--paths", "src"]), "folder", 0, "made");
    fs::write(request.join("src/file"), b"unsaved work\n").unwrap();
    fs::set_permissions(request.join("src"), fs::Permissions::from_mode(0o555)).unwrap();
    fs::set_permissions(&parent, fs::Permissions::from_mode(0o555)).unwrap();
    let output = f.run(&f.repo.path, &["folder", "remove", request.to_str().unwrap(), "--drop"]);
    fs::set_permissions(&parent, fs::Permissions::from_mode(0o755)).unwrap();
    fs::set_permissions(request.join("src"), fs::Permissions::from_mode(0o755)).unwrap();
    let report = json::check(output, "folder", 5, "failed");
    let lines = report.strings("lines");
    let listed = f.git.repo().canonicalize().unwrap().join("partial/other");
    let prefix = format!("{} was partly removed: git removed its worktree entry and left ", listed.display());
    assert!(lines.iter().any(|line| line.strip_prefix(&prefix)
        .is_some_and(|left| left.split(", ").any(|entry| entry == "src"))), "{lines:?}");
    assert!(lines.iter().any(|line| line == "the snapshot ref moved as the work was saved first"), "{lines:?}");
    assert!(!lines.iter().any(|line| line == "nothing else changed"), "{lines:?}");
    assert!(request.exists());
    assert!(f.git.list_refs("refs/wuji/dropped/").unwrap().is_empty());
}

#[cfg(unix)]
#[test]
fn drop_unreachable_folder_refused_without_changes() {
    use std::os::unix::fs::PermissionsExt;
    let f = Fixture::new(false);
    let parent = f.repo.path.join("shut");
    fs::create_dir(&parent).unwrap();
    let request = parent.join("other");
    json::check(f.run(&f.repo.path, &["folder", "request", "core", "other", request.to_str().unwrap(), "--paths", "src"]), "folder", 0, "made");
    let branch = "refs/heads/req/core/other";
    let tip = f.git.read_ref(branch).unwrap();
    let snapshot = wuji_types::snap_ref("core", "other").unwrap();
    let before = f.git.read_ref(&snapshot).unwrap();
    fs::set_permissions(&parent, fs::Permissions::from_mode(0o000)).unwrap();
    let inaccessible = fs::metadata(&request).unwrap_err().kind();
    let output = f.run(&f.repo.path, &["folder", "remove", request.to_str().unwrap(), "--drop"]);
    // Readable again before any assert, so the throwaway repository can be removed whatever the outcome.
    fs::set_permissions(&parent, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(inaccessible, std::io::ErrorKind::PermissionDenied);
    let report = json::check(output, "folder", 3, "refused");
    assert!(report.lines().contains("nothing changed"));
    assert!(request.exists());
    assert_eq!(f.git.read_ref(branch).unwrap(), tip);
    assert_eq!(f.git.read_ref(&snapshot).unwrap(), before);
    assert!(f.git.list_refs("refs/wuji/dropped/").unwrap().is_empty());
}
