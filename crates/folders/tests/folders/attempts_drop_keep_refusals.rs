// codechi:test zit
use super::attempt_support::{try_ref, Attempts};
use super::maintenance_support::{caller, worktree, ACTOR};
use crate::support::{folder_log, set_ref};
use crate::NO_WAIT;
use folders::record::record_path;
use std::{io::ErrorKind, path::PathBuf};
use wuji_api::{FileSystem, GitFolder};
use wuji_types::{FolderError, LockError, LockName, LockRecord};

const ALL_SAVED: &[(u32, bool)] = &[(1, true), (2, true), (3, true)];

type Case = (&'static str, fn(&Attempts), fn(&Attempts, &FolderError) -> bool);

fn record(a: &Attempts) -> PathBuf {
    record_path(&worktree(a.f.git, &try_ref(1)).admin_dir.unwrap())
}

fn holder() -> LockRecord {
    LockRecord { start: None, pid: 42, host: "other-host".into(), key: "attempt-lock-test".into(), since: 123 }
}

const CASES: &[Case] = &[
    (
        "no record",
        |a| assert!(a.f.files.remove_file(&record(a)).unwrap()),
        |a, e| matches!(e, FolderError::NotAFolder { path, .. } if *path == a.folder(1)),
    ),
    (
        "no admin folder",
        |a| {
            set_ref(a.f.git, &try_ref(3), None, &a.f.head);
            a.f.git.put_on_branch(&a.f.top, &try_ref(3), None).unwrap();
        },
        |a, e| matches!(e, FolderError::NotAFolder { path, .. } if *path == a.f.top),
    ),
    (
        "invalid record",
        |a| a.f.files.write_whole(&record(a), b"not a record\n").unwrap(),
        |a, e| matches!(e, FolderError::Record { path, .. } if *path == record(a)),
    ),
    (
        "unreadable record",
        |a| {
            assert!(a.f.files.remove_file(&record(a)).unwrap());
            a.f.files.create_dir_all(&record(a)).unwrap();
        },
        |a, e| matches!(e, FolderError::Io { path, source } if *path == record(a) && source.kind() == ErrorKind::IsADirectory),
    ),
    (
        "unreachable",
        |a| a.f.files.fail_entry_at(a.folder(1), ErrorKind::PermissionDenied),
        |a, e| matches!(e, FolderError::FolderUnreachable { path, why } if *path == a.folder(1) && !why.is_empty()),
    ),
    (
        "second folder locked",
        |a| a.f.log.hold_lock(&LockName::Folder("try-2".into()), holder()),
        |_, e| matches!(e, FolderError::Lock(LockError::Held { holder: held, .. }) if *held == holder()),
    ),
];

fn assert_refused_with_nothing_changed(run: fn(&Attempts) -> Result<(), FolderError>) {
    let mut wrong = Vec::new();
    for (label, arrange, refused) in CASES {
        let a = Attempts::with(2);
        arrange(&a);
        let (state, files) = (a.state(), a.f.files.tree());
        let answer = run(&a);
        if !matches!(&answer, Err(error) if refused(&a, error)) {
            wrong.push(format!("{label}: answered {answer:?}"));
        }
        if a.state() != state || a.f.files.tree() != files {
            wrong.push(format!("{label}: something changed"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn drop_refuses_an_attempt_it_cannot_tear_down_with_nothing_changed() {
    assert_refused_with_nothing_changed(|a| {
        caller(&a.f, || folders::drop_attempts_set_aside(
            a.f.git, folder_log!(a.f), &*a.f.files, "red", "one", ALL_SAVED, ACTOR, NO_WAIT)).map(drop)
    });
}

#[test]
fn keep_refuses_an_attempt_it_cannot_tear_down_with_nothing_changed() {
    assert_refused_with_nothing_changed(|a| {
        caller(&a.f, || folders::keep_set_aside(
            a.f.git, folder_log!(a.f), &*a.f.files, "red", "one", 2, ALL_SAVED, ACTOR, NO_WAIT)).map(drop)
    });
}
