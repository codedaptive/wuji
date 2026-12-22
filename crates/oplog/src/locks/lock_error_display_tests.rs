// codechi:test zit
//! Refusal texts: each test checks its variant names the holder (pid, host, key, since), path, zone or
//! reason it carries, and the action it tells the reader to take; one test checks that a refusal names the takeover
//! guards it removed.

use std::path::PathBuf;

use super::{LockError, LockRecord};

fn holder() -> LockRecord {
    LockRecord {
        start: None,
        pid: 4242,
        host: "build-mac".to_string(),
        key: "join:zone-a".to_string(),
        since: 1763030400,
    }
}

fn assert_names_holder(text: &str, path: &str) {
    for part in ["4242", "build-mac", "join:zone-a", "1763030400", path] {
        assert!(text.contains(part), "{text:?} lacks {part:?}");
    }
}

#[test]
fn lock_error_display_names_removed_guards() {
    let first = LockRecord { start: None, pid: 7, host: "build-mac".into(), key: "dead-one".into(), since: 11 };
    let second = LockRecord { start: None, pid: 8, host: "build-mac".into(), key: "dead-two".into(), since: 12 };
    let path = PathBuf::from("/repo/.git/wuji/locks/oplog.lock");
    let cases = [
        (LockError::Held { path: path.clone(), holder: holder(), removed_guards: vec![first.clone(), second] },
         Some("/repo/.git/wuji/locks/oplog.lock is held by pid 4242 on host build-mac for op join:zone-a since 1763030400 (unix seconds); wait for it to finish; removed dead takeover guards on the way: pid 7 on host build-mac for op dead-one since 11 (unix seconds), pid 8 on host build-mac for op dead-two since 12 (unix seconds)")),
        (LockError::Contended { path: path.clone(), removed_guards: vec![first.clone()] },
         Some("/repo/.git/wuji/locks/oplog.lock changed hands repeatedly while acquiring; try again; removed dead takeover guards on the way: pid 7 on host build-mac for op dead-one since 11 (unix seconds)")),
        (LockError::TakeoverInProgress { path: path.clone(), holder: holder(), removed_guards: vec![first.clone()] }, None),
        (LockError::Malformed { path: Some(path.clone()), reason: "bad record".into(), removed_guards: vec![first.clone()] }, None),
        (LockError::Io { path: path.clone(), source: std::io::Error::new(std::io::ErrorKind::PermissionDenied, "denied"), removed_guards: vec![first] }, None),
        (LockError::Held { path, holder: holder(), removed_guards: Vec::new() },
         Some("/repo/.git/wuji/locks/oplog.lock is held by pid 4242 on host build-mac for op join:zone-a since 1763030400 (unix seconds); wait for it to finish")),
    ];
    let mut failures = Vec::new();
    for (index, (error, expected)) in cases.into_iter().enumerate() {
        let text = error.to_string();
        if let Some(expected) = expected {
            if text != expected { failures.push(format!("row {index}: {text:?} != {expected:?}")); }
        } else {
            for part in ["removed dead takeover guards on the way: ", "pid 7", "host build-mac", "op dead-one", "since 11"] {
                if !text.contains(part) { failures.push(format!("row {index}: {text:?} lacks {part:?}")); }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn held_names_holder_path_and_says_wait() {
    let err = LockError::Held {
        path: PathBuf::from("/repo/.git/wuji/locks/land.lock"),
        holder: holder(),
        removed_guards: Vec::new(),
    };
    let text = err.to_string();
    assert_names_holder(&text, "/repo/.git/wuji/locks/land.lock");
    assert!(text.contains("wait for it to finish"), "{text}");
}

#[test]
fn takeover_in_progress_names_guard_holder_and_removal() {
    let err = LockError::TakeoverInProgress {
        path: PathBuf::from("/repo/.git/wuji/locks/land.lock.takeover"),
        holder: holder(),
        removed_guards: Vec::new(),
    };
    let text = err.to_string();
    assert_names_holder(&text, "/repo/.git/wuji/locks/land.lock.takeover");
    assert!(text.contains("running or crashed"), "{text}");
    assert!(text.contains("by hand"), "{text}");
}

#[test]
fn not_ours_with_holder_names_holder() {
    let err = LockError::NotOurs {
        path: PathBuf::from("/repo/.git/wuji/locks/join-zone-a.lock"),
        holder: Some(holder()),
    };
    let text = err.to_string();
    assert_names_holder(&text, "/repo/.git/wuji/locks/join-zone-a.lock");
    assert!(text.contains("leave it, its holder releases it"), "{text}");
}

#[test]
fn not_ours_without_file_says_no_lock_file() {
    let err = LockError::NotOurs {
        path: PathBuf::from("/repo/.git/wuji/locks/join-zone-a.lock"),
        holder: None,
    };
    let text = err.to_string();
    assert!(text.contains("/repo/.git/wuji/locks/join-zone-a.lock"), "{text}");
    assert!(text.contains("no lock file, so nothing to release"), "{text}");
}

#[test]
fn contended_names_path_and_says_try_again() {
    let err = LockError::Contended {
        path: PathBuf::from("/repo/.git/wuji/locks/land.lock"),
        removed_guards: Vec::new(),
    };
    assert_eq!(
        err.to_string(),
        "/repo/.git/wuji/locks/land.lock changed hands repeatedly while acquiring; try again"
    );
}

#[test]
fn bad_name_names_the_name_and_both_rules() {
    assert_eq!(
        LockError::BadName("a/b".to_string()).to_string(),
        r#"bad lock name "a/b": a zone is 1 to 100 ASCII letters, digits, '-', '_' or '.', not starting with '.'; a folder id is 1 to 100 ASCII bytes, not '.' or '..', with no '/', '\' or control character"#
    );
}

#[test]
fn bad_record_names_the_reason() {
    let text = LockError::BadRecord("host is empty".to_string()).to_string();
    assert!(text.contains("host is empty"), "{text}");
    assert!(text.contains("fix the host or op key given to the lock"), "{text}");
}

#[test]
fn malformed_names_path_and_reason() {
    let err = LockError::Malformed {
        path: Some(PathBuf::from("/repo/.git/wuji/locks/land.lock")),
        reason: "has 3 lines, not 4".to_string(),
        removed_guards: Vec::new(),
    };
    let text = err.to_string();
    assert!(text.contains("/repo/.git/wuji/locks/land.lock"), "{text}");
    assert!(text.contains("has 3 lines, not 4"), "{text}");
    assert!(text.contains("then remove it by hand"), "{text}");
}

#[test]
fn malformed_without_path_names_reason() {
    let err = LockError::Malformed {
        path: None,
        reason: "pid is empty".to_string(),
        removed_guards: Vec::new(),
    };
    let text = err.to_string();
    assert!(text.contains("pid is empty"), "{text}");
    assert!(text.contains("Wuji did not write this text, so check what did"), "{text}");
}

#[test]
fn host_unknown_names_the_reason() {
    let text = LockError::HostUnknown("the host name is empty".to_string()).to_string();
    assert!(text.contains("the host name is empty"), "{text}");
    #[cfg(unix)]
    assert!(text.contains("check that this machine's host name is set (gethostname gave no clean name)"), "{text}");
    #[cfg(windows)]
    assert!(text.contains(r"check that %SystemRoot%\System32\hostname.exe runs on this machine"), "{text}");
}

#[test]
fn io_names_path_and_cause() {
    let err = LockError::Io {
        path: PathBuf::from("/repo/.git/wuji/locks"),
        source: std::io::Error::new(std::io::ErrorKind::PermissionDenied, "denied here"),
        removed_guards: Vec::new(),
    };
    let text = err.to_string();
    assert!(text.contains("/repo/.git/wuji/locks"), "{text}");
    assert!(text.contains("denied here"), "{text}");
    assert!(text.contains("check that path's folder and its permissions, then run again"), "{text}");
}
