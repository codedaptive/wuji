// codechi:test zut
use crate::test_rows_tests::test_rows;
use crate::{FoldersMemory, FoldersMemoryAnswer as Answer};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::time::Duration;
use wuji_api::FoldersOps;
use wuji_types::{ConeSet, FolderError, LockWait};

#[test]
fn each_method_answers_what_the_test_set_for_it() {
    let folders = FoldersMemory::new();
    let mut calls = Vec::new();
    for row in test_rows() {
        folders.set_answer(row.answer);
        calls.push((row.name, row.call));
    }
    assert_eq!(calls.len(), 33);
    for (name, call) in calls.into_iter().rev() {
        let shown = call(&folders);
        assert!(shown.contains(&format!("why: \"{name}\"")), "{name}: {shown}");
    }
    assert!(folders.lock().answers.is_empty());
}

#[test]
fn no_answer_left_panics_naming_the_method() {
    for row in test_rows() {
        let folders = FoldersMemory::new();
        let payload = catch_unwind(AssertUnwindSafe(|| (row.call)(&folders))).unwrap_err();
        let message = payload.downcast_ref::<String>().cloned().unwrap_or_default();
        assert_eq!(message, format!("FoldersMemory: no answer set for {}", row.name));
    }
}

#[test]
#[should_panic(expected = "FoldersMemory: no answer set for narrow_waiting")]
fn another_methods_answer_does_not_answer() {
    let folders = FoldersMemory::new();
    folders.set_answer(Answer::WidenWaiting(Ok(ConeSet { paths: vec!["src".into()], changed: true })));
    let wait = LockWait { bound: Duration::ZERO, notify: &|_, _| {} };
    drop(folders.narrow_waiting(Path::new("f"), &["src".into()], wait));
}

#[test]
fn a_refusal_keeps_the_answer_and_records_the_call() {
    let folders = FoldersMemory::new();
    let wait = LockWait { bound: Duration::ZERO, notify: &|_, _| {} };
    folders.set_answer(Answer::DropAttemptsSetAside(Ok((vec![1], Vec::new()))));
    folders.set_answer(Answer::KeepSetAside(Err(FolderError::StepRefused { why: "kept".into() })));
    folders.set_answer(Answer::WidenWaiting(Ok(ConeSet { paths: vec!["src".into()], changed: true })));
    let rows = [
        ("drop_attempts zone", folders.drop_attempts_set_aside("..", "r1", &[], "ann", wait).err()),
        ("drop_attempts request", folders.drop_attempts_set_aside("api", "a/b", &[], "ann", wait).err()),
        ("keep zone", folders.keep_set_aside("..", "r1", 1, &[], "ann", wait).err()),
        ("keep request", folders.keep_set_aside("api", "a/b", 1, &[], "ann", wait).err()),
        ("keep attempt zero", folders.keep_set_aside("api", "r1", 0, &[], "ann", wait).err()),
        ("widen outside", folders.widen_waiting(Path::new("f"), &["../x".into()], wait).err()),
        ("widen no paths", folders.widen_waiting(Path::new("f"), &[], wait).err()),
    ];
    for (name, refusal) in rows {
        assert!(matches!(refusal, Some(FolderError::Plan(_))), "{name}: {refusal:?}");
    }
    assert_eq!(folders.lock().answers.len(), 3);
    assert_eq!(folders.calls().len(), 7);
}
