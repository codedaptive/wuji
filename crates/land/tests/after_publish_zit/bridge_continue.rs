// codechi:test zit
use crate::fixture::{commit, pause, refs, set_ref, setup, zone, ACTOR};
use git_memory::GitMemory;
use join_memory::{JoinCall, JoinMemory, JoinMemoryAnswer};
use land::{after_publish_pausing, pause_zone_replay, resolve_zone_replay};
use oplog_memory::LogMemory;
use std::path::{Path, PathBuf};
use system_memory::Memory;
use wuji_api::{FileSystem, GitObjects, GitRefs};
use wuji_types::{
    ContinueLine, JoinError, MappedCommit, MappedReplay, Oid, Receipts, ReplayResult, Settled, ZoneMove,
    ZoneResolveError, ZoneResolved,
};

fn bridge_history() -> (GitMemory, Oid, Oid, Oid, Oid, Oid, Oid) {
    let (git, base, origin, first) = setup();
    let partner = commit(&git, std::slice::from_ref(&base), "partner\n");
    let bridge = git.commit_tree(&git.tree_of(&first).unwrap(), &[first.clone(), partner.clone()],
        "bridge\n", None, None).unwrap();
    let tip = commit(&git, std::slice::from_ref(&bridge), "tip\n");
    set_ref(&git, "refs/heads/zone/b", &tip);
    (git, base, origin, first, partner, bridge, tip)
}

#[test]
fn resolve_zone_replay_continues_only_the_first_parent_line() {
    for conflicted in [false, true] {
        let (git, _, origin, first, partner, _, tip) = bridge_history();
        let log = LogMemory::new(&git);
        let join = JoinMemory::new(&git);
        let fs = Memory::new();
        let folder = Path::new("/repo");
        let tree = git.tree_of(&tip).unwrap();
        let mut paused = pause(&origin, &tip, &tree);
        paused.commit = first.clone();
        paused.remaining = vec![partner.clone(), tip.clone()];
        pause_zone_replay(&git, &fs, folder, &paused).unwrap();
        let receipts = Receipts(&|_: &Path| false);
        let file = PathBuf::from("a.txt");
        join.set_answer(JoinMemoryAnswer::WriteConflictedFiles(Ok((vec![file.clone()], vec![], vec![]))));
        resolve_zone_replay(&git, &log, &join, &fs, folder, &tree, ACTOR, &receipts, &[]).unwrap();
        let resolved = commit(&git, std::slice::from_ref(&origin), "first resolved\n");
        let new_tip = commit(&git, std::slice::from_ref(&resolved), "tip replayed\n");
        join.set_answer(JoinMemoryAnswer::ReadMarkedFiles(Ok(vec![])));
        join.set_answer(JoinMemoryAnswer::ContinueLine(Ok(ContinueLine {
            replay: vec![tip.clone()], not_replayed: vec![partner.clone()],
        })));
        join.set_answer(JoinMemoryAnswer::ResolvedCommitOf(Ok(resolved.clone())));
        let result = if conflicted {
            ReplayResult::Conflicted { commit: tip.clone(), replayed_tip: resolved.clone(), remaining: vec![],
                tree: tree.clone(), files: vec![file.clone()] }
        } else {
            ReplayResult::Clean(new_tip.clone())
        };
        let mapped = if conflicted {
            vec![MappedCommit { source: first.clone(), replayed: resolved.clone() }]
        } else {
            vec![MappedCommit { source: first.clone(), replayed: resolved.clone() },
                MappedCommit { source: tip.clone(), replayed: new_tip.clone() }]
        };
        join.set_answer(JoinMemoryAnswer::ReplayMappedContinued(Ok(Settled {
            answer: MappedReplay { result, mapped }, settled: vec![],
        })));
        let answer = resolve_zone_replay(&git, &log, &join, &fs, folder, &tree, ACTOR, &receipts, &[]).unwrap();
        assert_eq!(join.calls(), vec![
            JoinCall::WriteConflictedFiles { folder: folder.to_path_buf(), tree: tree.clone(), files: vec![file.clone()] },
            JoinCall::ReadMarkedFiles { folder: folder.to_path_buf(), files: vec![file] },
            JoinCall::ContinueLine { commit: first.clone(), remaining: vec![partner.clone(), tip.clone()], tip: tip.clone() },
            JoinCall::ResolvedCommitOf { commit: first.clone(), replayed_tip: origin.clone(), resolved_tree: tree.clone() },
            JoinCall::ReplayMappedContinued { onto: origin.clone(), commit: first, resolved,
                replayed_tip: origin, remaining: vec![tip.clone()] },
        ], "conflicted={conflicted}");
        match answer.answer {
            ZoneResolved::Moved { zone_move, not_replayed, .. } if !conflicted => {
                assert_eq!(not_replayed, vec![partner.clone()]);
                assert_eq!(zone_move, ZoneMove::Moved { zone: "b".into(), old: tip, new: new_tip, rebase: vec![] });
            }
            ZoneResolved::Paused { pause, not_replayed } if conflicted => {
                assert_eq!(not_replayed, vec![partner.clone()]);
                assert_eq!(pause.commit, tip);
                assert_eq!(pause.remaining, Vec::<Oid>::new());
            }
            other => panic!("unexpected answer for conflicted={conflicted}: {other:?}"),
        }
        assert_eq!(git.read_ref(&format!("refs/wuji/replayed/b/{partner}")).unwrap(), None);
    }
}

#[test]
fn resolve_zone_replay_retry_after_failed_move_answers_empty_not_replayed() {
    let (git, _, origin, first, partner, _, tip) = bridge_history();
    let log = LogMemory::new(&git);
    let join = JoinMemory::new(&git);
    let fs = Memory::new();
    let folder = Path::new("/repo");
    let tree = git.tree_of(&tip).unwrap();
    let mut paused = pause(&origin, &tip, &tree);
    paused.commit = first.clone();
    paused.remaining = vec![partner.clone(), tip.clone()];
    let state = pause_zone_replay(&git, &fs, folder, &paused).unwrap();
    let receipts = Receipts(&|_: &Path| false);
    let file = PathBuf::from("a.txt");
    join.set_answer(JoinMemoryAnswer::WriteConflictedFiles(Ok((vec![file.clone()], vec![], vec![]))));
    resolve_zone_replay(&git, &log, &join, &fs, folder, &tree, ACTOR, &receipts, &[]).unwrap();
    let resolved = commit(&git, std::slice::from_ref(&origin), "first resolved\n");
    let new_tip = commit(&git, std::slice::from_ref(&resolved), "tip replayed\n");
    join.set_answer(JoinMemoryAnswer::ReadMarkedFiles(Ok(vec![])));
    join.set_answer(JoinMemoryAnswer::ContinueLine(Ok(ContinueLine {
        replay: vec![tip.clone()], not_replayed: vec![partner.clone()],
    })));
    join.set_answer(JoinMemoryAnswer::ResolvedCommitOf(Ok(resolved.clone())));
    join.set_answer(JoinMemoryAnswer::ReplayMappedContinued(Ok(Settled {
        answer: MappedReplay { result: ReplayResult::Clean(new_tip.clone()), mapped: vec![
            MappedCommit { source: first.clone(), replayed: resolved.clone() },
            MappedCommit { source: tip.clone(), replayed: new_tip.clone() },
        ] }, settled: vec![],
    })));
    log.fail_once("apply", wuji_types::OplogError::StepRefused { why: "move failed".into() });
    assert!(matches!(resolve_zone_replay(&git, &log, &join, &fs, folder, &tree, ACTOR, &receipts, &[]),
        Err(ZoneResolveError::Oplog(wuji_types::OplogError::StepRefused { .. }))));
    let saved = String::from_utf8(fs.read(&state).unwrap().unwrap()).unwrap();
    assert!(!saved.contains("not_replayed"));
    assert!(saved.contains(&format!("\"new_tip\":\"{new_tip}\"")));
    assert!(saved.contains(&format!("\"folder_tree\":\"{tree}\"")));
    assert_eq!(git.read_ref("refs/heads/zone/b").unwrap(), Some(tip.clone()));
    let calls = join.calls();
    assert_eq!(calls, vec![
        JoinCall::WriteConflictedFiles { folder: folder.to_path_buf(), tree: tree.clone(), files: vec![file.clone()] },
        JoinCall::ReadMarkedFiles { folder: folder.to_path_buf(), files: vec![file] },
        JoinCall::ContinueLine { commit: first.clone(), remaining: vec![partner, tip.clone()], tip: tip.clone() },
        JoinCall::ResolvedCommitOf { commit: first.clone(), replayed_tip: origin.clone(), resolved_tree: tree.clone() },
        JoinCall::ReplayMappedContinued { onto: origin.clone(), commit: first, resolved,
            replayed_tip: origin, remaining: vec![tip.clone()] },
    ]);
    let retry = resolve_zone_replay(&git, &log, &join, &fs, folder, &tree, ACTOR, &receipts, &[]).unwrap();
    assert_eq!(retry.answer, ZoneResolved::Moved { zone_move: ZoneMove::Moved {
        zone: "b".into(), old: tip, new: new_tip.clone(), rebase: vec![],
    }, folder_tree: tree, not_replayed: vec![] });
    assert_eq!(join.calls(), calls);
    assert_eq!(git.read_ref("refs/heads/zone/b").unwrap(), Some(new_tip));
    assert_eq!(fs.read(&state).unwrap(), None);
}

#[test]
fn resolve_zone_replay_refuses_off_line_pause_and_fresh_replay_recovers() {
    let (git, base, origin, _, partner, _, tip) = bridge_history();
    let log = LogMemory::new(&git);
    let join = JoinMemory::new(&git);
    let fs = Memory::new();
    let folder = Path::new("/repo");
    let tree = git.tree_of(&tip).unwrap();
    let mut paused = pause(&origin, &tip, &tree);
    paused.commit = partner.clone();
    paused.remaining = vec![partner.clone(), tip.clone()];
    let state = pause_zone_replay(&git, &fs, folder, &paused).unwrap();
    let file = PathBuf::from("a.txt");
    let receipts = Receipts(&|_: &Path| false);
    join.set_answer(JoinMemoryAnswer::WriteConflictedFiles(Ok((vec![file.clone()], vec![], vec![]))));
    resolve_zone_replay(&git, &log, &join, &fs, folder, &tree, ACTOR, &receipts, &[]).unwrap();
    fs.write_whole(&folder.join(&file), b"resolved content\n").unwrap();
    let state_before = fs.read(&state).unwrap();
    let file_before = fs.read(&folder.join(&file)).unwrap();
    join.set_answer(JoinMemoryAnswer::ReadMarkedFiles(Ok(vec![])));
    join.set_answer(JoinMemoryAnswer::ContinueLine(Err(JoinError::PausedOffLine {
        paused: partner.clone(), tip: tip.clone(),
    })));
    let error = resolve_zone_replay(&git, &log, &join, &fs, folder, &tree, ACTOR, &receipts, &[]).unwrap_err();
    assert!(matches!(error, ZoneResolveError::Join(JoinError::PausedOffLine { paused, tip: actual_tip })
        if paused == partner && actual_tip == tip));
    assert_eq!(join.calls(), vec![
        JoinCall::WriteConflictedFiles { folder: folder.to_path_buf(), tree: tree.clone(), files: vec![file.clone()] },
        JoinCall::ReadMarkedFiles { folder: folder.to_path_buf(), files: vec![file.clone()] },
        JoinCall::ContinueLine { commit: partner.clone(), remaining: vec![partner.clone(), tip.clone()], tip: tip.clone() },
    ]);
    assert_eq!(fs.read(&state).unwrap(), state_before);
    assert_eq!(fs.read(&folder.join(&file)).unwrap(), file_before);
    assert_eq!(git.read_ref("refs/heads/zone/b").unwrap(), Some(tip.clone()));

    assert!(fs.remove_file(&state).unwrap());
    let fresh = JoinMemory::new(&git);
    let new_tip = commit(&git, std::slice::from_ref(&origin), "fresh replay\n");
    fresh.set_answer(JoinMemoryAnswer::ReplayMapped(Ok(Settled { answer: MappedReplay {
        result: ReplayResult::Clean(new_tip.clone()),
        mapped: vec![MappedCommit { source: tip.clone(), replayed: new_tip.clone() }],
    }, settled: vec![] })));
    let (moves, pauses) = after_publish_pausing(&git, &log, &fresh, &refs(), &zone("land"), &[zone("b")],
        ACTOR, &receipts).unwrap();
    assert!(pauses.is_empty());
    assert_eq!(moves[1].answer, ZoneMove::Moved { zone: "b".into(), old: tip, new: new_tip.clone(), rebase: vec![] });
    assert_eq!(git.read_ref("refs/heads/zone/b").unwrap(), Some(new_tip));
    assert_eq!(fresh.calls(), vec![JoinCall::ReplayMapped {
        base, tip: "refs/heads/zone/b".into(), onto: origin,
    }]);
}
