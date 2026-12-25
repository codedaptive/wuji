// codechi:test zut
use crate::test_git::{commit::commit, none::none, oid::oid, set_ref::set_ref, test_git};
use crate::{JoinMemory, JoinMemoryAnswer as Answer};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use wuji_api::JoinOps;
use wuji_types::{
    JoinError, MappedCommit, MappedReplay, MarkedFile, MergeTreeOutcome, Oid, Receipts, ReplayResult, Settled,
};

const TOPIC: &str = "refs/heads/topic";

fn mapped(source: &Oid, replayed: &Oid) -> Settled<MappedReplay> {
    let mapped = vec![MappedCommit { source: source.clone(), replayed: replayed.clone() }];
    Settled { answer: MappedReplay { result: ReplayResult::Clean(replayed.clone()), mapped }, settled: vec!["s.txt".into()] }
}

#[test]
fn replay_mapped() {
    let (git, r) = (test_git(), Receipts(&none));
    let (onto, base, tip) = (commit(&git, "onto.txt"), commit(&git, "base.txt"), commit(&git, "tip.txt"));
    let join = JoinMemory::new(&git);
    join.set_answer(Answer::ReplayMapped(Ok(mapped(&base, &oid("a")))));
    set_ref(&git, TOPIC, &tip);
    assert_eq!(join.replay_mapped(&base, TOPIC, &onto, &r), Ok(mapped(&base, &oid("a"))));
}

#[test]
fn replay_mapped_by_id() {
    let (git, r) = (test_git(), Receipts(&none));
    let (onto, base, tip) = (commit(&git, "onto.txt"), commit(&git, "base.txt"), commit(&git, "tip.txt"));
    let join = JoinMemory::new(&git);
    join.set_answer(Answer::ReplayMappedById(Ok(mapped(&tip, &oid("b")))));
    assert_eq!(join.replay_mapped_by_id(&base, &tip, &onto, &r), Ok(mapped(&tip, &oid("b"))));
}

#[test]
fn replay_mapped_continued() {
    let (git, r) = (test_git(), Receipts(&none));
    let onto = commit(&git, "onto.txt");
    let join = JoinMemory::new(&git);
    join.set_answer(Answer::ReplayMappedContinued(Ok(mapped(&oid("4"), &oid("c")))));
    let call = |onto: &Oid| join.replay_mapped_continued(onto, &oid("4"), &oid("5"), &oid("6"), &[], &r);
    assert_eq!(call(&oid("1")), Err(JoinError::OntoMissing(oid("1"))), "onto_missing");
    assert_eq!(call(&onto), Ok(mapped(&oid("4"), &oid("c"))), "answer_set");
}

#[test]
fn settle_receipts() {
    let (git, r) = (test_git(), Receipts(&none));
    let join = JoinMemory::new(&git);
    let as_given = Settled { answer: MergeTreeOutcome::Clean(oid("a")), settled: vec![] };
    assert_eq!(join.settle_receipts(&oid("1"), MergeTreeOutcome::Clean(oid("a")), &r), Ok(as_given), "clean");
    let settled = Settled { answer: MergeTreeOutcome::Clean(oid("e")), settled: vec![PathBuf::from("c.txt")] };
    join.set_answer(Answer::SettleReceipts(Ok(settled.clone())));
    let conflicted = MergeTreeOutcome::Conflicted { tree: oid("d"), files: vec!["c.txt".into()] };
    assert_eq!(join.settle_receipts(&oid("1"), conflicted, &r), Ok(settled), "conflicted");
}

#[test]
fn answered_only_from_what_the_test_set() {
    let git = test_git();
    let join = JoinMemory::new(&git);
    let marked = vec![MarkedFile { path: "m.txt".into(), lines: vec![3, 7] }];
    let written = (vec![PathBuf::from("a")], vec![PathBuf::from("b")], vec![PathBuf::from("c")]);
    join.set_answer(Answer::ResolvedCommitOf(Ok(oid("7"))));
    join.set_answer(Answer::ReplayRangeStartWithOrigin(Ok(Some(oid("8")))));
    join.set_answer(Answer::ReadMarkedFiles(Ok(marked.clone())));
    join.set_answer(Answer::WriteConflictedFiles(Ok(written.clone())));
    assert_eq!(join.resolved_commit_of(&oid("1"), &oid("2"), &oid("3")), Ok(oid("7")), "resolved_commit_of");
    assert_eq!(join.replay_range_start_with_origin(&oid("1"), None, &oid("2"), None), Ok(Some(oid("8"))), "range_start");
    assert_eq!(join.read_marked_files(Path::new("f"), &[]).unwrap(), marked, "read_marked_files");
    assert_eq!(join.write_conflicted_files(Path::new("f"), &oid("1"), vec![]).unwrap(), written, "write_conflicted_files");
}

#[test]
#[should_panic(expected = "JoinMemory: no answer set for read_marked_files")]
fn another_methods_answer_does_not_answer() {
    let git = test_git();
    let join = JoinMemory::new(&git);
    join.set_answer(Answer::ResolvedCommitOf(Ok(oid("b"))));
    drop(join.read_marked_files(Path::new("f"), &[]));
}

fn panic_message(call: &dyn Fn()) -> String {
    let payload = catch_unwind(AssertUnwindSafe(call)).unwrap_err();
    payload.downcast_ref::<String>().cloned().unwrap_or_default()
}

struct Row<'a> {
    name: &'static str,
    expected: &'static str,
    call: &'a dyn Fn(),
}

#[test]
fn no_answer_left_panics_naming_the_method() {
    let (git, r) = (test_git(), Receipts(&none));
    let (onto, base, tip) = (commit(&git, "onto.txt"), commit(&git, "base.txt"), commit(&git, "tip.txt"));
    set_ref(&git, TOPIC, &tip);
    let join = JoinMemory::new(&git);
    let f = Path::new("f");
    let rows = [
        Row {
            name: "replay_mapped",
            expected: "JoinMemory: no answer set for replay_mapped",
            call: &|| drop(join.replay_mapped(&base, TOPIC, &onto, &r)),
        },
        Row {
            name: "replay_mapped_by_id",
            expected: "JoinMemory: no answer set for replay_mapped_by_id",
            call: &|| drop(join.replay_mapped_by_id(&base, &tip, &onto, &r)),
        },
        Row {
            name: "replay_mapped_continued",
            expected: "JoinMemory: no answer set for replay_mapped_continued",
            call: &|| drop(join.replay_mapped_continued(&onto, &tip, &tip, &tip, &[], &r)),
        },
        Row {
            name: "resolved_commit_of",
            expected: "JoinMemory: no answer set for resolved_commit_of",
            call: &|| drop(join.resolved_commit_of(&tip, &tip, &tip)),
        },
        Row {
            name: "replay_range_start_with_origin",
            expected: "JoinMemory: no answer set for replay_range_start_with_origin",
            call: &|| drop(join.replay_range_start_with_origin(&tip, None, &tip, None)),
        },
        Row {
            name: "settle_receipts",
            expected: "JoinMemory: no answer set for settle_receipts",
            call: &|| {
                drop(join.settle_receipts(&onto, MergeTreeOutcome::Conflicted { tree: tip.clone(), files: vec![] }, &r))
            },
        },
        Row {
            name: "read_marked_files",
            expected: "JoinMemory: no answer set for read_marked_files",
            call: &|| drop(join.read_marked_files(f, &[])),
        },
        Row {
            name: "write_conflicted_files",
            expected: "JoinMemory: no answer set for write_conflicted_files",
            call: &|| drop(join.write_conflicted_files(f, &tip, vec![])),
        },
    ];
    for Row { name, expected, call } in rows {
        assert_eq!(panic_message(call), expected, "{name}");
    }
}
