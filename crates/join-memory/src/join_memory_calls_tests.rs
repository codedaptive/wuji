// codechi:test zut
use crate::test_git::{none::none, oid::oid, test_git};
use crate::{JoinCall, JoinMemory, JoinMemoryAnswer};
use std::path::{Path, PathBuf};
use wuji_api::JoinOps;
use wuji_types::{ContinueLine, MergeTreeOutcome, Receipts};

#[test]
fn calls() {
    let git = test_git();
    let join = JoinMemory::new(&git);
    let receipts = Receipts(&none);
    join.set_answer(JoinMemoryAnswer::ContinueLine(Ok(ContinueLine { replay: vec![], not_replayed: vec![] })));
    join.set_answer(JoinMemoryAnswer::ResolvedCommitOf(Ok(oid("f"))));
    join.set_answer(JoinMemoryAnswer::ReplayRangeStartWithOrigin(Ok(None)));
    join.set_answer(JoinMemoryAnswer::ReadMarkedFiles(Ok(Vec::new())));
    join.set_answer(JoinMemoryAnswer::WriteConflictedFiles(Ok((Vec::new(), Vec::new(), Vec::new()))));
    let _ = join.replay_mapped(&oid("1"), "refs/heads/topic", &oid("2"), &receipts);
    let _ = join.replay_mapped_by_id(&oid("1"), &oid("3"), &oid("2"), &receipts);
    let _ = join.replay_mapped_continued(&oid("2"), &oid("4"), &oid("5"), &oid("6"), &[oid("7"), oid("8")], &receipts);
    let _ = join.resolved_commit_of(&oid("4"), &oid("6"), &oid("9"));
    let _ = join.continue_line(&oid("4"), &[oid("7"), oid("8")], &oid("9"));
    let _ = join.replay_range_start_with_origin(&oid("a"), Some(&oid("b")), &oid("c"), None);
    let _ = join.settle_receipts(&oid("2"), MergeTreeOutcome::Clean(oid("d")), &receipts);
    let _ = join.read_marked_files(Path::new("folder"), &[PathBuf::from("x.txt")]);
    let _ = join.write_conflicted_files(Path::new("folder"), &oid("e"), vec![PathBuf::from("y.txt")]);
    let rows = [
        ("replay_mapped", JoinCall::ReplayMapped { base: oid("1"), tip: "refs/heads/topic".into(), onto: oid("2") }),
        ("replay_mapped_by_id", JoinCall::ReplayMappedById { base: oid("1"), tip: oid("3"), onto: oid("2") }),
        ("replay_mapped_continued", JoinCall::ReplayMappedContinued {
            onto: oid("2"), commit: oid("4"), resolved: oid("5"), replayed_tip: oid("6"), remaining: vec![oid("7"), oid("8")],
        }),
        ("resolved_commit_of", JoinCall::ResolvedCommitOf { commit: oid("4"), replayed_tip: oid("6"), resolved_tree: oid("9") }),
        ("continue_line", JoinCall::ContinueLine { commit: oid("4"), remaining: vec![oid("7"), oid("8")], tip: oid("9") }),
        ("replay_range_start_with_origin", JoinCall::ReplayRangeStartWithOrigin {
            zone_tip: oid("a"), origin_tip: Some(oid("b")), request_tip: oid("c"), base: None,
        }),
        ("settle_receipts", JoinCall::SettleReceipts { onto: oid("2"), outcome: MergeTreeOutcome::Clean(oid("d")) }),
        ("read_marked_files", JoinCall::ReadMarkedFiles { folder: "folder".into(), files: vec!["x.txt".into()] }),
        ("write_conflicted_files", JoinCall::WriteConflictedFiles {
            folder: "folder".into(), tree: oid("e"), files: vec!["y.txt".into()],
        }),
    ];
    let calls = join.calls();
    assert_eq!(calls.len(), rows.len());
    for ((label, expected), call) in rows.into_iter().zip(calls) {
        assert_eq!(call, expected, "{label}");
    }
}
