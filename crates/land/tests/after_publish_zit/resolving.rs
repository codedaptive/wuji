// codechi:test zit
use crate::fixture::{commit, pause, set_ref, setup, ACTOR};
use join_memory::{JoinCall, JoinMemory, JoinMemoryAnswer};
use land::{pause_zone_replay, resolve_zone_replay};
use oplog_memory::LogMemory;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use system_memory::Memory;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs, LogOps};
use wuji_types::{
    ContinueLine, MappedCommit, MappedReplay, MarkedFile, Oid, Receipts, RefMove, ReplayResult, Settled, ZoneMove, ZoneResolveError,
    ZoneResolved,
};

#[test]
fn resolve_zone_replay_preserves_first_of_two_resolutions() {
    let (git, _, origin, first) = setup();
    let tip = commit(&git, std::slice::from_ref(&first), "second\n");
    set_ref(&git, "refs/heads/zone/b", &tip);
    let log = LogMemory::new(&git);
    let join = JoinMemory::new(&git);
    let fs = Memory::new();
    let folder = Path::new("/repo");
    let a = PathBuf::from("a.txt");
    let b = PathBuf::from("b.txt");
    let original = git.tree_of(&tip).unwrap();
    let a_blob = git.write_blob(b"resolved-a\n").unwrap();
    let b_blob = git.write_blob(b"resolved-b\n").unwrap();
    let first_tree = git.tree_of_files(&[("a.txt".into(), a_blob.clone())]).unwrap();
    let second_tree = git.tree_of_files(&[("b.txt".into(), b_blob.clone())]).unwrap();
    let final_tree = git.tree_of_files(&[("a.txt".into(), a_blob), ("b.txt".into(), b_blob)]).unwrap();
    let first_new = commit(&git, std::slice::from_ref(&origin), "resolved first\n");
    let new = commit(&git, std::slice::from_ref(&first_new), "resolved second\n");
    let mut paused = pause(&origin, &tip, &original);
    paused.commit = first.clone();
    paused.remaining = vec![tip.clone()];
    let state = pause_zone_replay(&git, &fs, folder, &paused).unwrap();
    let receipts = Receipts(&|_: &Path| false);
    join.set_answer(JoinMemoryAnswer::WriteConflictedFiles(Ok((vec![a.clone()], vec![], vec![]))));
    assert_eq!(resolve_zone_replay(&git, &log, &join, &fs, folder, &original, ACTOR, &receipts, &[]).unwrap().answer,
        ZoneResolved::FilesWritten { written: vec![a.clone()], skipped: vec![], gitlinks: vec![] });
    join.set_answer(JoinMemoryAnswer::ReadMarkedFiles(Ok(vec![])));
    join.set_answer(JoinMemoryAnswer::ContinueLine(Ok(ContinueLine { replay: vec![tip.clone()], not_replayed: vec![] })));
    join.set_answer(JoinMemoryAnswer::ResolvedCommitOf(Ok(first_new.clone())));
    join.set_answer(JoinMemoryAnswer::ReplayMappedContinued(Ok(Settled { answer: MappedReplay {
        result: ReplayResult::Conflicted { commit: tip.clone(), replayed_tip: first_new.clone(), remaining: vec![],
            tree: original.clone(), files: vec![b.clone()] },
        mapped: vec![MappedCommit { source: first.clone(), replayed: first_new.clone() }],
    }, settled: vec![] })));
    fs.write_whole(&folder.join(&a), b"resolved-a\n").unwrap();
    let answer = resolve_zone_replay(&git, &log, &join, &fs, folder, &first_tree, ACTOR, &receipts, &[]).unwrap();
    let ZoneResolved::Paused { pause: second, .. } = answer.answer else { panic!("expected second pause") };
    assert_eq!(second.commit, tip);
    assert_eq!(second.files, vec![b.clone()]);
    assert_eq!(second.resolved, vec![a.clone()]);
    assert_eq!(git.read_ref("refs/heads/zone/b").unwrap(), Some(tip.clone()));
    assert!(fs.read(&state).unwrap().is_some());
    join.set_answer(JoinMemoryAnswer::WriteConflictedFiles(Ok((vec![b.clone()], vec![], vec![]))));
    assert_eq!(resolve_zone_replay(&git, &log, &join, &fs, folder, &first_tree, ACTOR, &receipts, &[]).unwrap().answer,
        ZoneResolved::FilesWritten { written: vec![b.clone()], skipped: vec![], gitlinks: vec![] });
    join.set_answer(JoinMemoryAnswer::ReadMarkedFiles(Ok(vec![])));
    join.set_answer(JoinMemoryAnswer::ContinueLine(Ok(ContinueLine { replay: vec![], not_replayed: vec![] })));
    join.set_answer(JoinMemoryAnswer::ResolvedCommitOf(Ok(new.clone())));
    join.set_answer(JoinMemoryAnswer::ReplayMappedContinued(Ok(Settled { answer: MappedReplay {
        result: ReplayResult::Clean(new.clone()),
        mapped: vec![MappedCommit { source: tip.clone(), replayed: new.clone() }],
    }, settled: vec![] })));
    fs.write_whole(&folder.join(&b), b"resolved-b\n").unwrap();
    let answer = resolve_zone_replay(&git, &log, &join, &fs, folder, &final_tree, ACTOR, &receipts, &[]).unwrap();
    assert_eq!(join.calls(), vec![
        JoinCall::WriteConflictedFiles { folder: folder.to_path_buf(), tree: original.clone(), files: vec![a.clone()] },
        JoinCall::ReadMarkedFiles { folder: folder.to_path_buf(), files: vec![a.clone()] },
        JoinCall::ContinueLine { commit: first.clone(), remaining: vec![tip.clone()], tip: tip.clone() },
        JoinCall::ResolvedCommitOf { commit: first.clone(), replayed_tip: origin.clone(), resolved_tree: first_tree.clone() },
        JoinCall::ReplayMappedContinued { onto: origin.clone(), commit: first.clone(), resolved: first_new.clone(), replayed_tip: origin.clone(), remaining: vec![tip.clone()] },
        JoinCall::WriteConflictedFiles { folder: folder.to_path_buf(), tree: original.clone(), files: vec![b.clone()] },
        JoinCall::ReadMarkedFiles { folder: folder.to_path_buf(), files: vec![b.clone()] },
        JoinCall::ContinueLine { commit: tip.clone(), remaining: vec![], tip: tip.clone() },
        JoinCall::ResolvedCommitOf { commit: tip.clone(), replayed_tip: first_new.clone(), resolved_tree: second_tree.clone() },
        JoinCall::ReplayMappedContinued { onto: origin.clone(), commit: tip.clone(), resolved: new.clone(), replayed_tip: first_new.clone(), remaining: vec![] },
    ]);
    assert_eq!(answer.answer, ZoneResolved::Moved { zone_move: ZoneMove::Moved { zone: "b".into(),
        old: tip.clone(), new: new.clone(), rebase: vec![] }, folder_tree: final_tree, not_replayed: vec![] });
    assert_eq!(git.read_ref("refs/heads/zone/b").unwrap(), Some(new.clone()));
    assert_eq!(git.read_ref(&format!("refs/wuji/replayed/b/{first}")).unwrap(), Some(first_new));
    assert_eq!(git.read_ref(&format!("refs/wuji/replayed/b/{tip}")).unwrap(), Some(new));
    assert_eq!(fs.read(&state).unwrap(), None);
}

const MARKED: &[u8] = b"<<<<<<< 0123456789abcdef0123456789abcdef01234567\nA long paragraph describes the first version of the document with enough detail to stand alone on one line without any wrapping in the underlying file.\n=======\nA shorter paragraph describes the other version of the document.\n>>>>>>> fedcba9876543210fedcba9876543210fedcba98\n";

fn second_conflict_still_marked(second_name: &str) {
    let (git, _, origin, first) = setup();
    let tip = commit(&git, std::slice::from_ref(&first), "second\n");
    set_ref(&git, "refs/heads/zone/b", &tip);
    let log = LogMemory::new(&git);
    let join = JoinMemory::new(&git);
    let fs = Memory::new();
    let folder = Path::new("/repo");
    let a = PathBuf::from("a.txt");
    let second_file = PathBuf::from(second_name);
    let original = git.tree_of(&tip).unwrap();
    let clean_tree = git.tree_of_files(&[("a.txt".into(), git.write_blob(b"first resolution\n").unwrap())]).unwrap();
    let first_new = commit(&git, std::slice::from_ref(&origin), "first resolved\n");
    let mut paused = pause(&origin, &tip, &original);
    paused.commit = first.clone();
    paused.remaining = vec![tip.clone()];
    let state = pause_zone_replay(&git, &fs, folder, &paused).unwrap();
    let receipts = Receipts(&|_: &Path| false);
    join.set_answer(JoinMemoryAnswer::WriteConflictedFiles(Ok((vec![a.clone()], vec![], vec![]))));
    assert_eq!(resolve_zone_replay(&git, &log, &join, &fs, folder, &original, ACTOR, &receipts, &[]).unwrap().answer,
        ZoneResolved::FilesWritten { written: vec![a.clone()], skipped: vec![], gitlinks: vec![] });
    fs.write_whole(&folder.join(&a), b"first resolution\n").unwrap();
    join.set_answer(JoinMemoryAnswer::ReadMarkedFiles(Ok(vec![])));
    join.set_answer(JoinMemoryAnswer::ContinueLine(Ok(ContinueLine { replay: vec![tip.clone()], not_replayed: vec![] })));
    join.set_answer(JoinMemoryAnswer::ResolvedCommitOf(Ok(first_new.clone())));
    join.set_answer(JoinMemoryAnswer::ReplayMappedContinued(Ok(Settled { answer: MappedReplay {
        result: ReplayResult::Conflicted { commit: tip.clone(), replayed_tip: first_new.clone(), remaining: vec![],
            tree: original.clone(), files: vec![second_file.clone()] },
        mapped: vec![MappedCommit { source: first.clone(), replayed: first_new.clone() }],
    }, settled: vec![] })));
    let next = resolve_zone_replay(&git, &log, &join, &fs, folder, &clean_tree, ACTOR, &receipts, &[]).unwrap();
    assert!(matches!(next.answer, ZoneResolved::Paused { pause, .. } if pause.commit == tip && pause.files == vec![second_file.clone()]));
    join.set_answer(JoinMemoryAnswer::WriteConflictedFiles(Ok((vec![second_file.clone()], vec![], vec![]))));
    assert_eq!(resolve_zone_replay(&git, &log, &join, &fs, folder, &clean_tree, ACTOR, &receipts, &[]).unwrap().answer,
        ZoneResolved::FilesWritten { written: vec![second_file.clone()], skipped: vec![], gitlinks: vec![] });
    fs.write_whole(&folder.join(&second_file), MARKED).unwrap();
    let marked = MarkedFile { path: second_file.clone(), lines: vec![1, 3, 5] };
    join.set_answer(JoinMemoryAnswer::ReadMarkedFiles(Ok(vec![marked.clone()])));
    let before = fs.read(&state).unwrap();
    let error = resolve_zone_replay(&git, &log, &join, &fs, folder, &clean_tree, ACTOR, &receipts, &[]).unwrap_err();
    assert!(matches!(error, ZoneResolveError::StillMarked { files } if files == vec![marked]));
    assert_eq!(fs.read(&state).unwrap(), before);
    assert_eq!(git.read_ref("refs/heads/zone/b").unwrap(), Some(tip.clone()));
    assert_eq!(join.calls(), vec![
        JoinCall::WriteConflictedFiles { folder: folder.to_path_buf(), tree: original.clone(), files: vec![a.clone()] },
        JoinCall::ReadMarkedFiles { folder: folder.to_path_buf(), files: vec![a] },
        JoinCall::ContinueLine { commit: first.clone(), remaining: vec![tip.clone()], tip: tip.clone() },
        JoinCall::ResolvedCommitOf { commit: first.clone(), replayed_tip: origin.clone(), resolved_tree: clean_tree },
        JoinCall::ReplayMappedContinued { onto: origin.clone(), commit: first, resolved: first_new,
            replayed_tip: origin, remaining: vec![tip] },
        JoinCall::WriteConflictedFiles { folder: folder.to_path_buf(), tree: original, files: vec![second_file.clone()] },
        JoinCall::ReadMarkedFiles { folder: folder.to_path_buf(), files: vec![second_file] },
    ]);
}

#[test]
fn resolve_zone_replay_second_conflict_on_same_file_refuses_markers() {
    second_conflict_still_marked("a.txt");
}

#[test]
fn resolve_zone_replay_second_conflict_on_different_file_refuses_markers() {
    second_conflict_still_marked("b.txt");
}

fn folder_bytes_override_caller_tree(caller_bytes: &[u8], folder_bytes: Option<&[u8]>) {
    let (git, _, origin, tip) = setup();
    let log = LogMemory::new(&git);
    let join = JoinMemory::new(&git);
    let fs = Memory::new();
    let folder = Path::new("/repo");
    let a = PathBuf::from("a.txt");
    let empty = git.tree_of(&tip).unwrap();
    let caller_tree = git.tree_of_files(&[("a.txt".into(), git.write_blob(caller_bytes).unwrap())]).unwrap();
    let expected = match folder_bytes {
        Some(bytes) => git.tree_of_files(&[("a.txt".into(), git.write_blob(bytes).unwrap())]).unwrap(),
        None => git.tree_of_files(&[]).unwrap(),
    };
    pause_zone_replay(&git, &fs, folder, &pause(&origin, &tip, &empty)).unwrap();
    let receipts = Receipts(&|_: &Path| false);
    join.set_answer(JoinMemoryAnswer::WriteConflictedFiles(Ok((vec![a.clone()], vec![], vec![]))));
    assert_eq!(resolve_zone_replay(&git, &log, &join, &fs, folder, &caller_tree, ACTOR, &receipts, &[]).unwrap().answer,
        ZoneResolved::FilesWritten { written: vec![a.clone()], skipped: vec![], gitlinks: vec![] });
    if let Some(bytes) = folder_bytes { fs.write_whole(&folder.join(&a), bytes).unwrap(); }
    let new = commit(&git, std::slice::from_ref(&origin), "resolved\n");
    join.set_answer(JoinMemoryAnswer::ReadMarkedFiles(Ok(vec![])));
    join.set_answer(JoinMemoryAnswer::ContinueLine(Ok(ContinueLine { replay: vec![], not_replayed: vec![] })));
    join.set_answer(JoinMemoryAnswer::ResolvedCommitOf(Ok(new.clone())));
    join.set_answer(JoinMemoryAnswer::ReplayMappedContinued(Ok(Settled { answer: MappedReplay {
        result: ReplayResult::Clean(new.clone()), mapped: vec![MappedCommit { source: tip.clone(), replayed: new.clone() }],
    }, settled: vec![] })));
    let answer = resolve_zone_replay(&git, &log, &join, &fs, folder, &caller_tree, ACTOR, &receipts, &[]).unwrap();
    let calls = join.calls();
    let resolved = calls.iter().find_map(|call| match call {
        JoinCall::ResolvedCommitOf { resolved_tree, .. } => Some(resolved_tree),
        _ => None,
    }).unwrap();
    assert_eq!(resolved, &expected);
    assert_eq!(answer.answer, ZoneResolved::Moved { zone_move: ZoneMove::Moved { zone: "b".into(),
        old: tip, new: new.clone(), rebase: vec![] }, folder_tree: expected, not_replayed: vec![] });
    assert_eq!(git.read_ref("refs/heads/zone/b").unwrap(), Some(new));
}

#[test]
fn resolve_zone_replay_clean_folder_overrides_marked_caller_tree() {
    folder_bytes_override_caller_tree(MARKED, Some(b"folder resolution\n"));
}

#[test]
fn resolve_zone_replay_clean_folder_overrides_other_caller_bytes() {
    folder_bytes_override_caller_tree(b"different caller bytes\n", Some(b"folder resolution\n"));
}

#[test]
fn resolve_zone_replay_deleted_folder_file_overrides_caller_tree() {
    folder_bytes_override_caller_tree(b"caller retains file\n", None);
}

#[test]
fn resolve_zone_replay_repeated_marked_refusals_then_clean_resolution() {
    let (git, _, origin, tip) = setup();
    let log = LogMemory::new(&git);
    let join = JoinMemory::new(&git);
    let fs = Memory::new();
    let folder = Path::new("/repo");
    let a = PathBuf::from("a.txt");
    let tree = git.tree_of(&tip).unwrap();
    let state = pause_zone_replay(&git, &fs, folder, &pause(&origin, &tip, &tree)).unwrap();
    let receipts = Receipts(&|_: &Path| false);
    join.set_answer(JoinMemoryAnswer::WriteConflictedFiles(Ok((vec![a.clone()], vec![], vec![]))));
    assert_eq!(resolve_zone_replay(&git, &log, &join, &fs, folder, &tree, ACTOR, &receipts, &[]).unwrap().answer,
        ZoneResolved::FilesWritten { written: vec![a.clone()], skipped: vec![], gitlinks: vec![] });
    fs.write_whole(&folder.join(&a), MARKED).unwrap();
    let marked = MarkedFile { path: a.clone(), lines: vec![1, 3, 5] };
    let before = fs.read(&state).unwrap();
    for _ in 0..2 {
        join.set_answer(JoinMemoryAnswer::ReadMarkedFiles(Ok(vec![marked.clone()])));
        let error = resolve_zone_replay(&git, &log, &join, &fs, folder, &tree, ACTOR, &receipts, &[]).unwrap_err();
        assert!(matches!(error, ZoneResolveError::StillMarked { files } if files == vec![marked.clone()]));
        assert_eq!(fs.read(&state).unwrap(), before);
        assert_eq!(git.read_ref("refs/heads/zone/b").unwrap(), Some(tip.clone()));
    }
    fs.write_whole(&folder.join(&a), b"clean resolution after retries\n").unwrap();
    let clean_tree = git.tree_of_files(&[("a.txt".into(), git.write_blob(b"clean resolution after retries\n").unwrap())]).unwrap();
    let new = commit(&git, std::slice::from_ref(&origin), "resolved\n");
    join.set_answer(JoinMemoryAnswer::ReadMarkedFiles(Ok(vec![])));
    join.set_answer(JoinMemoryAnswer::ContinueLine(Ok(ContinueLine { replay: vec![], not_replayed: vec![] })));
    join.set_answer(JoinMemoryAnswer::ResolvedCommitOf(Ok(new.clone())));
    join.set_answer(JoinMemoryAnswer::ReplayMappedContinued(Ok(Settled { answer: MappedReplay {
        result: ReplayResult::Clean(new.clone()), mapped: vec![MappedCommit { source: tip.clone(), replayed: new.clone() }],
    }, settled: vec![] })));
    let answer = resolve_zone_replay(&git, &log, &join, &fs, folder, &clean_tree, ACTOR, &receipts, &[]).unwrap();
    assert_eq!(answer.answer, ZoneResolved::Moved { zone_move: ZoneMove::Moved { zone: "b".into(),
        old: tip, new: new.clone(), rebase: vec![] }, folder_tree: clean_tree, not_replayed: vec![] });
    assert_eq!(git.read_ref("refs/heads/zone/b").unwrap(), Some(new));
    let calls = join.calls();
    let resolved = calls.iter().find_map(|call| match call {
        JoinCall::ResolvedCommitOf { resolved_tree, .. } => Some(resolved_tree),
        _ => None,
    }).unwrap();
    let blob = git.tree_entry(resolved, &a).unwrap().unwrap();
    assert_eq!(git.object_bytes(&[blob]).unwrap(), vec![b"clean resolution after retries\n".to_vec()]);
}

#[test]
fn resolve_zone_replay_repeats_after_move_without_another_op() {
    let (git, _, origin, tip) = setup();
    let log = LogMemory::new(&git);
    let join = JoinMemory::new(&git);
    let fs = Memory::new();
    let folder = Path::new("/repo");
    let tree = git.tree_of(&tip).unwrap();
    let state = pause_zone_replay(&git, &fs, folder, &pause(&origin, &tip, &tree)).unwrap();
    let new = commit(&git, std::slice::from_ref(&origin), "resolved\n");
    let receipts = Receipts(&|_: &Path| false);
    join.set_answer(JoinMemoryAnswer::WriteConflictedFiles(Ok((vec![PathBuf::from("a.txt")], vec![], vec![]))));
    resolve_zone_replay(&git, &log, &join, &fs, folder, &tree, ACTOR, &receipts, &[]).unwrap();
    join.set_answer(JoinMemoryAnswer::ReadMarkedFiles(Ok(vec![])));
    join.set_answer(JoinMemoryAnswer::ContinueLine(Ok(ContinueLine { replay: vec![], not_replayed: vec![] })));
    join.set_answer(JoinMemoryAnswer::ResolvedCommitOf(Ok(new.clone())));
    join.set_answer(JoinMemoryAnswer::ReplayMappedContinued(Ok(Settled { answer: MappedReplay {
        result: ReplayResult::Clean(new.clone()),
        mapped: vec![MappedCommit { source: tip.clone(), replayed: new.clone() }],
    }, settled: vec![] })));
    let first = resolve_zone_replay(&git, &log, &join, &fs, folder, &tree, ACTOR, &receipts, &[]).unwrap();
    assert_eq!(first.answer, ZoneResolved::Moved { zone_move: ZoneMove::Moved { zone: "b".into(),
        old: tip.clone(), new: new.clone(), rebase: vec![] }, folder_tree: tree.clone(), not_replayed: vec![] });
    let records = log.read_op_log().unwrap().records;
    let saved = format!(concat!("{{\"zone\":\"b\",\"tip\":\"{}\",\"origin\":\"{}\",\"commit\":\"{}\",",
        "\"replayed_tip\":\"{}\",\"tree\":\"{}\",\"files\":[\"a.txt\"],\"resolved\":[\"a.txt\"],",
        "\"remaining\":[],\"mapped\":[{{\"source\":\"{}\",\"replayed\":\"{}\"}}],\"deletes\":[],\"writes\":[],",
        "\"files_written\":true,\"new_tip\":\"{}\",\"folder_tree\":\"{}\"}}\n"),
        tip, origin, tip, origin, tree, tip, new, new, tree);
    fs.write_whole(&state, saved.as_bytes()).unwrap();
    let repeated = resolve_zone_replay(&git, &log, &join, &fs, folder, &tree, ACTOR, &receipts, &[]).unwrap();
    assert_eq!(join.calls(), vec![
        JoinCall::WriteConflictedFiles { folder: folder.to_path_buf(), tree: tree.clone(), files: vec![PathBuf::from("a.txt")] },
        JoinCall::ReadMarkedFiles { folder: folder.to_path_buf(), files: vec![PathBuf::from("a.txt")] },
        JoinCall::ContinueLine { commit: tip.clone(), remaining: vec![], tip: tip.clone() },
        JoinCall::ResolvedCommitOf { commit: tip.clone(), replayed_tip: origin.clone(), resolved_tree: tree.clone() },
        JoinCall::ReplayMappedContinued { onto: origin.clone(), commit: tip.clone(), resolved: new.clone(), replayed_tip: origin.clone(), remaining: vec![] },
    ]);
    assert_eq!(repeated.answer, first.answer);
    assert!(repeated.settled.is_empty());
    assert_eq!(git.read_ref("refs/heads/zone/b").unwrap(), Some(new));
    assert_eq!(log.read_op_log().unwrap().records, records);
    assert_eq!(fs.read(&state).unwrap(), None);
}

#[test]
fn resolve_zone_replay_deletes_consumed_publishing_records() {
    let (git, base, origin, tip) = setup();
    let source1 = commit(&git, std::slice::from_ref(&base), "source one\n");
    let source2 = commit(&git, std::slice::from_ref(&source1), "source two\n");
    let held1 = commit(&git, std::slice::from_ref(&base), "held one\n");
    let held2 = commit(&git, std::slice::from_ref(&held1), "held two\n");
    let record1 = format!("refs/wuji/replayed/land/{source1}");
    let record2 = format!("refs/wuji/replayed/land/{source2}");
    set_ref(&git, &record1, &held1);
    set_ref(&git, &record2, &held2);
    set_ref(&git, "refs/heads/zone/land", &tip);
    let log = LogMemory::new(&git);
    let join = JoinMemory::new(&git);
    let fs = Memory::new();
    let folder = Path::new("/repo");
    let tree = git.tree_of(&tip).unwrap();
    let mut paused = pause(&origin, &tip, &tree);
    paused.zone = "land".into();
    let zero = Oid::parse("0000000000000000000000000000000000000000").unwrap();
    paused.deletes = vec![RefMove { refname: record1.clone(), old: Some(held1), new: zero.clone() },
        RefMove { refname: record2.clone(), old: Some(held2), new: zero }];
    let deletes = paused.deletes.clone();
    let state = pause_zone_replay(&git, &fs, folder, &paused).unwrap();
    let new = commit(&git, std::slice::from_ref(&origin), "resolved\n");
    let receipts = Receipts(&|_: &Path| false);
    join.set_answer(JoinMemoryAnswer::WriteConflictedFiles(Ok((vec![PathBuf::from("a.txt")], vec![], vec![]))));
    resolve_zone_replay(&git, &log, &join, &fs, folder, &tree, ACTOR, &receipts, &[]).unwrap();
    join.set_answer(JoinMemoryAnswer::ReadMarkedFiles(Ok(vec![])));
    join.set_answer(JoinMemoryAnswer::ContinueLine(Ok(ContinueLine { replay: vec![], not_replayed: vec![] })));
    join.set_answer(JoinMemoryAnswer::ResolvedCommitOf(Ok(new.clone())));
    join.set_answer(JoinMemoryAnswer::ReplayMappedContinued(Ok(Settled { answer: MappedReplay {
        result: ReplayResult::Clean(new.clone()),
        mapped: vec![MappedCommit { source: tip.clone(), replayed: new.clone() }],
    }, settled: vec![] })));
    let answer = resolve_zone_replay(&git, &log, &join, &fs, folder, &tree, ACTOR, &receipts, &[]).unwrap();
    assert_eq!(join.calls(), vec![
        JoinCall::WriteConflictedFiles { folder: folder.to_path_buf(), tree: tree.clone(), files: vec![PathBuf::from("a.txt")] },
        JoinCall::ReadMarkedFiles { folder: folder.to_path_buf(), files: vec![PathBuf::from("a.txt")] },
        JoinCall::ContinueLine { commit: tip.clone(), remaining: vec![], tip: tip.clone() },
        JoinCall::ResolvedCommitOf { commit: tip.clone(), replayed_tip: origin.clone(), resolved_tree: tree.clone() },
        JoinCall::ReplayMappedContinued { onto: origin.clone(), commit: tip.clone(), resolved: new.clone(), replayed_tip: origin.clone(), remaining: vec![] },
    ]);
    assert_eq!(answer.answer, ZoneResolved::Moved { zone_move: ZoneMove::Moved { zone: "land".into(),
        old: tip.clone(), new: new.clone(), rebase: vec![] }, folder_tree: tree, not_replayed: vec![] });
    assert_eq!(git.read_ref("refs/heads/zone/land").unwrap(), Some(new.clone()));
    assert_eq!(git.read_ref(&record1).unwrap(), None);
    assert_eq!(git.read_ref(&record2).unwrap(), None);
    assert_eq!(git.read_ref(&format!("refs/wuji/replayed/land/{tip}")).unwrap(), Some(new.clone()));
    assert_eq!(fs.read(&state).unwrap(), None);
    let records = log.read_op_log().unwrap().records;
    let done: Vec<_> = records.iter().filter(|record| record.kind == "after-publish" && record.phase == wuji_types::OpPhase::Done).collect();
    assert_eq!(done.len(), 1);
    assert_eq!(done[0].moves.len(), 4);
    for entry in deletes.into_iter().chain([
        RefMove { refname: "refs/heads/zone/land".into(), old: Some(tip.clone()), new: new.clone() },
        RefMove { refname: format!("refs/wuji/replayed/land/{tip}"), old: None, new },
    ]) {
        assert!(done[0].moves.contains(&entry));
    }
}

#[test]
fn resolve_zone_replay_refuses_stale_zone_and_preserves_state() {
    let (git, _, origin, tip) = setup();
    let log = LogMemory::new(&git);
    let join = JoinMemory::new(&git);
    let fs = Memory::new();
    let folder = Path::new("/repo");
    let tree = git.tree_of(&tip).unwrap();
    let state = pause_zone_replay(&git, &fs, folder, &pause(&origin, &tip, &tree)).unwrap();
    let before = fs.read(&state).unwrap();
    set_ref(&git, "refs/heads/zone/b", &origin);
    let error = resolve_zone_replay(&git, &log, &join, &fs, folder, &tree, ACTOR,
        &Receipts(&|_: &Path| false), &[]).unwrap_err();
    assert!(matches!(error, ZoneResolveError::StateStale { state: actual, refname, expected, actual: found }
        if actual == state && refname == "refs/heads/zone/b" && expected == Some(tip) && found == Some(origin.clone())));
    assert_eq!(git.read_ref("refs/heads/zone/b").unwrap(), Some(origin));
    assert_eq!(fs.read(&state).unwrap(), before);
}

#[test]
fn resolve_zone_replay_removes_linked_worktree_state() {
    let (git, _, origin, tip) = setup();
    let fs = Arc::new(Memory::new());
    let git = git.with_files(fs.clone());
    let folder = Path::new("/linked/zone");
    git.worktree_add(folder, &tip, None).unwrap();
    let log = LogMemory::new(&git);
    let join = JoinMemory::new(&git);
    let tree = git.tree_of(&tip).unwrap();
    let state = PathBuf::from("/repo/.git/worktrees/zone/wuji-zone-replay.json");
    assert_eq!(pause_zone_replay(&git, fs.as_ref(), folder, &pause(&origin, &tip, &tree)).unwrap(), state);
    assert!(fs.read(&state).unwrap().is_some());
    let receipts = Receipts(&|_: &Path| false);
    join.set_answer(JoinMemoryAnswer::WriteConflictedFiles(Ok((vec![PathBuf::from("a.txt")], vec![], vec![]))));
    assert_eq!(resolve_zone_replay(&git, &log, &join, fs.as_ref(), folder, &tree, ACTOR, &receipts, &[]).unwrap().answer,
        ZoneResolved::FilesWritten { written: vec![PathBuf::from("a.txt")], skipped: vec![], gitlinks: vec![] });
    let replayed = commit(&git, std::slice::from_ref(&origin), "resolved\n");
    join.set_answer(JoinMemoryAnswer::ReadMarkedFiles(Ok(vec![])));
    join.set_answer(JoinMemoryAnswer::ContinueLine(Ok(ContinueLine { replay: vec![], not_replayed: vec![] })));
    join.set_answer(JoinMemoryAnswer::ResolvedCommitOf(Ok(replayed.clone())));
    join.set_answer(JoinMemoryAnswer::ReplayMappedContinued(Ok(Settled { answer: MappedReplay {
        result: ReplayResult::Clean(replayed.clone()),
        mapped: vec![MappedCommit { source: tip.clone(), replayed: replayed.clone() }],
    }, settled: vec![] })));
    assert_eq!(resolve_zone_replay(&git, &log, &join, fs.as_ref(), folder, &tree, ACTOR, &receipts, &[]).unwrap().answer,
        ZoneResolved::Moved { zone_move: ZoneMove::Moved { zone: "b".into(), old: tip.clone(), new: replayed.clone(), rebase: vec![] }, folder_tree: tree.clone(), not_replayed: vec![] });
    assert_eq!(join.calls(), vec![
        JoinCall::WriteConflictedFiles { folder: folder.to_path_buf(), tree: tree.clone(), files: vec![PathBuf::from("a.txt")] },
        JoinCall::ReadMarkedFiles { folder: folder.to_path_buf(), files: vec![PathBuf::from("a.txt")] },
        JoinCall::ContinueLine { commit: tip.clone(), remaining: vec![], tip: tip.clone() },
        JoinCall::ResolvedCommitOf { commit: tip.clone(), replayed_tip: origin.clone(), resolved_tree: tree.clone() },
        JoinCall::ReplayMappedContinued { onto: origin.clone(), commit: tip.clone(), resolved: replayed.clone(), replayed_tip: origin.clone(), remaining: vec![] },
    ]);
    assert_eq!(git.read_ref("refs/heads/zone/b").unwrap(), Some(replayed));
    assert_eq!(fs.read(&state).unwrap(), None);
}

#[test]
fn resolve_zone_replay_writes_files_refuses_markers_then_moves_zone() {
    let (git, _, origin, tip) = setup();
    let log = LogMemory::new(&git);
    let join = JoinMemory::new(&git);
    let fs = Memory::new();
    let folder = Path::new("/repo");
    let tree = git.tree_of(&tip).unwrap();
    let state = pause_zone_replay(&git, &fs, folder, &pause(&origin, &tip, &tree)).unwrap();
    let receipts = Receipts(&|_: &Path| false);
    let path = PathBuf::from("a.txt");
    join.set_answer(JoinMemoryAnswer::WriteConflictedFiles(Ok((vec![path.clone()], vec![], vec![]))));
    let written = resolve_zone_replay(&git, &log, &join, &fs, folder, &tree, ACTOR, &receipts, &[]).unwrap();
    assert_eq!(written.answer, ZoneResolved::FilesWritten { written: vec![path.clone()], skipped: vec![], gitlinks: vec![] });
    assert_eq!(git.read_ref("refs/heads/zone/b").unwrap(), Some(tip.clone()));
    join.set_answer(JoinMemoryAnswer::ReadMarkedFiles(Ok(vec![MarkedFile { path: path.clone(), lines: vec![1, 3] }])));
    let error = resolve_zone_replay(&git, &log, &join, &fs, folder, &tree, ACTOR, &receipts, &[]).unwrap_err();
    assert!(matches!(error, ZoneResolveError::StillMarked { files } if files == vec![MarkedFile { path: path.clone(), lines: vec![1, 3] }]));
    assert!(fs.read(&state).unwrap().is_some());
    let replayed = commit(&git, std::slice::from_ref(&origin), "resolved\n");
    join.set_answer(JoinMemoryAnswer::ReadMarkedFiles(Ok(vec![])));
    join.set_answer(JoinMemoryAnswer::ContinueLine(Ok(ContinueLine { replay: vec![], not_replayed: vec![] })));
    join.set_answer(JoinMemoryAnswer::ResolvedCommitOf(Ok(replayed.clone())));
    join.set_answer(JoinMemoryAnswer::ReplayMappedContinued(Ok(Settled { answer: MappedReplay {
        result: ReplayResult::Clean(replayed.clone()),
        mapped: vec![MappedCommit { source: tip.clone(), replayed: replayed.clone() }],
    }, settled: vec![] })));
    let finished = resolve_zone_replay(&git, &log, &join, &fs, folder, &tree, ACTOR, &receipts, &[]).unwrap();
    assert_eq!(join.calls(), vec![
        JoinCall::WriteConflictedFiles { folder: folder.to_path_buf(), tree: tree.clone(), files: vec![path.clone()] },
        JoinCall::ReadMarkedFiles { folder: folder.to_path_buf(), files: vec![path.clone()] },
        JoinCall::ReadMarkedFiles { folder: folder.to_path_buf(), files: vec![path.clone()] },
        JoinCall::ContinueLine { commit: tip.clone(), remaining: vec![], tip: tip.clone() },
        JoinCall::ResolvedCommitOf { commit: tip.clone(), replayed_tip: origin.clone(), resolved_tree: tree.clone() },
        JoinCall::ReplayMappedContinued { onto: origin.clone(), commit: tip.clone(), resolved: replayed.clone(), replayed_tip: origin.clone(), remaining: vec![] },
    ]);
    assert_eq!(finished.answer, ZoneResolved::Moved { zone_move: ZoneMove::Moved { zone: "b".into(),
        old: tip.clone(), new: replayed.clone(), rebase: vec![] }, folder_tree: tree, not_replayed: vec![] });
    assert_eq!(git.read_ref("refs/heads/zone/b").unwrap(), Some(replayed.clone()));
    assert_eq!(git.read_ref(&format!("refs/wuji/replayed/b/{tip}")).unwrap(), Some(replayed));
    assert_eq!(fs.read(&state).unwrap(), None);
}
