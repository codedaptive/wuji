// codechi:test zit
use crate::fixture::{commit, pause, refs, set_ref, setup, zone, ACTOR};
use git_memory::GitMemory;
use join_memory::{JoinCall, JoinMemory, JoinMemoryAnswer};
use land::{after_publish_pausing, pause_zone_replay, resolve_zone_replay};
use oplog_memory::LogMemory;
use std::path::{Path, PathBuf};
use system_memory::Memory;
use wuji_api::{FileSystem, GitObjects, GitRefs};
use wuji_types::{ContinueLine, MappedCommit, MappedReplay, Oid, Receipts, ReplayResult, Settled, ZoneMove, ZoneResolved};

fn bridge_history() -> (GitMemory, Oid, Oid, Oid, Oid, Oid) {
    let (git, base, origin, first) = setup();
    let partner = commit(&git, &[base], "partner\n");
    let bridge = git.commit_tree(&git.tree_of(&first).unwrap(), &[first.clone(), partner.clone()],
        "bridge\n", None, None).unwrap();
    let tip = commit(&git, std::slice::from_ref(&bridge), "tip\n");
    set_ref(&git, "refs/heads/zone/b", &tip);
    (git, origin, first, partner, bridge, tip)
}

fn two_bridge_history() -> (GitMemory, Oid, Oid, Oid, Oid, Oid, Oid, Oid, Oid) {
    let (git, base, origin, first) = setup();
    let partner1 = commit(&git, std::slice::from_ref(&base), "partner one\n");
    let bridge1 = git.commit_tree(&git.tree_of(&first).unwrap(), &[first.clone(), partner1.clone()],
        "bridge one\n", None, None).unwrap();
    let partner2 = commit(&git, std::slice::from_ref(&base), "partner two\n");
    let bridge2 = git.commit_tree(&git.tree_of(&bridge1).unwrap(), &[bridge1.clone(), partner2.clone()],
        "bridge two\n", None, None).unwrap();
    let tip = commit(&git, std::slice::from_ref(&bridge2), "tip\n");
    set_ref(&git, "refs/heads/zone/b", &tip);
    (git, base, origin, first, partner1, partner2, bridge1, bridge2, tip)
}

#[test]
fn fresh_move_from_original_tip_moves_zone_to_join_answer_with_two_bridges() {
    let (git, base, origin, first, partner1, partner2, bridge1, bridge2, tip) = two_bridge_history();
    assert_eq!(git.tree_of(&bridge1).unwrap(), git.tree_of(&first).unwrap());
    assert_eq!(git.tree_of(&bridge2).unwrap(), git.tree_of(&bridge1).unwrap());
    assert_eq!(git.commit_info(&bridge1).unwrap().parents, vec![first.clone(), partner1.clone()]);
    assert_eq!(git.commit_info(&bridge2).unwrap().parents, vec![bridge1.clone(), partner2.clone()]);

    let first_new = commit(&git, std::slice::from_ref(&origin), "first replayed\n");
    let bridge1_new = git.commit_tree(&git.tree_of(&first_new).unwrap(), &[first_new.clone(), partner1],
        "bridge one replayed\n", None, None).unwrap();
    let bridge2_new = git.commit_tree(&git.tree_of(&bridge1_new).unwrap(), &[bridge1_new.clone(), partner2],
        "bridge two replayed\n", None, None).unwrap();
    let new_tip = commit(&git, std::slice::from_ref(&bridge2_new), "tip replayed\n");
    let log = LogMemory::new(&git);
    let join = JoinMemory::new(&git);
    join.set_answer(JoinMemoryAnswer::ReplayMapped(Ok(Settled { answer: MappedReplay {
        result: ReplayResult::Clean(new_tip.clone()),
        mapped: vec![MappedCommit { source: first.clone(), replayed: first_new.clone() },
            MappedCommit { source: bridge1.clone(), replayed: bridge1_new.clone() },
            MappedCommit { source: bridge2.clone(), replayed: bridge2_new.clone() },
            MappedCommit { source: tip.clone(), replayed: new_tip.clone() }],
    }, settled: vec![] })));
    let (moves, pauses) = after_publish_pausing(&git, &log, &join, &refs(), &zone("land"), &[zone("b")],
        ACTOR, &Receipts(&|_: &Path| false)).unwrap();
    assert_eq!(join.calls(), vec![JoinCall::ReplayMapped {
        base: base.clone(), tip: "refs/heads/zone/b".into(), onto: origin.clone(),
    }]);
    assert!(pauses.is_empty());
    assert_eq!(moves[1].answer, ZoneMove::Moved { zone: "b".into(), old: tip.clone(),
        new: new_tip.clone(), rebase: vec![] });
    assert_eq!(git.read_ref("refs/heads/zone/b").unwrap(), Some(new_tip.clone()));
    for (source, replayed) in [(first, first_new), (bridge1, bridge1_new), (bridge2, bridge2_new), (tip, new_tip)] {
        assert_eq!(git.read_ref(&format!("refs/wuji/replayed/b/{source}")).unwrap(), Some(replayed));
    }
}

#[test]
fn resolve_zone_replay_carries_bridge_and_keeps_staged_resolutions() {
    let (git, origin, first, partner, bridge, tip) = bridge_history();
    let log = LogMemory::new(&git);
    let join = JoinMemory::new(&git);
    let fs = Memory::new();
    let folder = Path::new("/repo");
    let a = PathBuf::from("a.txt");
    let b = PathBuf::from("b.txt");
    let c = PathBuf::from("c.txt");
    let original = git.tree_of(&tip).unwrap();
    let a_blob = git.write_blob(b"resolved-a\n").unwrap();
    let b_blob = git.write_blob(b"resolved-b\n").unwrap();
    let c_blob = git.write_blob(b"resolved-c\n").unwrap();
    let resolved_tree = git.tree_of_files(&[("a.txt".into(), a_blob), ("b.txt".into(), b_blob),
        ("c.txt".into(), c_blob)]).unwrap();
    let first_new = git.commit_tree(&resolved_tree, std::slice::from_ref(&origin), "first resolved\n", None, None).unwrap();
    let bridge_new = git.commit_tree(&git.tree_of(&first_new).unwrap(), &[first_new.clone(), partner],
        "bridge replayed\n", None, None).unwrap();
    let new_tip = commit(&git, std::slice::from_ref(&bridge_new), "tip replayed\n");
    let mut paused = pause(&origin, &tip, &original);
    paused.commit = first.clone();
    paused.files = vec![a.clone(), b.clone(), c.clone()];
    paused.remaining = vec![bridge.clone(), tip.clone()];
    let state = pause_zone_replay(&git, &fs, folder, &paused).unwrap();
    let receipts = Receipts(&|_: &Path| false);
    join.set_answer(JoinMemoryAnswer::WriteConflictedFiles(Ok((vec![a.clone(), b.clone(), c.clone()], vec![], vec![]))));
    assert_eq!(resolve_zone_replay(&git, &log, &join, &fs, folder, &original, ACTOR, &receipts, &[]).unwrap().answer,
        ZoneResolved::FilesWritten { written: vec![a.clone(), b.clone(), c.clone()], skipped: vec![], gitlinks: vec![] });
    join.set_answer(JoinMemoryAnswer::ReadMarkedFiles(Ok(vec![])));
    join.set_answer(JoinMemoryAnswer::ContinueLine(Ok(ContinueLine { replay: vec![bridge.clone(), tip.clone()], not_replayed: vec![] })));
    join.set_answer(JoinMemoryAnswer::ResolvedCommitOf(Ok(first_new.clone())));
    join.set_answer(JoinMemoryAnswer::ReplayMappedContinued(Ok(Settled { answer: MappedReplay {
        result: ReplayResult::Clean(new_tip.clone()),
        mapped: vec![MappedCommit { source: first.clone(), replayed: first_new.clone() },
            MappedCommit { source: bridge.clone(), replayed: bridge_new.clone() },
            MappedCommit { source: tip.clone(), replayed: new_tip.clone() }],
    }, settled: vec![] })));
    let answer = resolve_zone_replay(&git, &log, &join, &fs, folder, &resolved_tree, ACTOR, &receipts, &[]).unwrap();
    assert_eq!(answer.answer, ZoneResolved::Moved { zone_move: ZoneMove::Moved { zone: "b".into(),
        old: tip.clone(), new: new_tip.clone(), rebase: vec![] }, folder_tree: resolved_tree.clone(), not_replayed: vec![] });
    assert_eq!(git.read_ref("refs/heads/zone/b").unwrap(), Some(new_tip.clone()));
    assert_eq!(git.read_ref(&format!("refs/wuji/replayed/b/{first}")).unwrap(), Some(first_new.clone()));
    assert_eq!(git.read_ref(&format!("refs/wuji/replayed/b/{bridge}")).unwrap(), Some(bridge_new));
    assert_eq!(git.read_ref(&format!("refs/wuji/replayed/b/{tip}")).unwrap(), Some(new_tip));
    assert_eq!(fs.read(&state).unwrap(), None);
    assert_eq!(join.calls(), vec![
        JoinCall::WriteConflictedFiles { folder: folder.to_path_buf(), tree: original, files: vec![a.clone(), b.clone(), c.clone()] },
        JoinCall::ReadMarkedFiles { folder: folder.to_path_buf(), files: vec![a, b, c] },
        JoinCall::ContinueLine { commit: first.clone(), remaining: vec![bridge.clone(), tip.clone()], tip: tip.clone() },
        JoinCall::ResolvedCommitOf { commit: first.clone(), replayed_tip: origin.clone(), resolved_tree },
        JoinCall::ReplayMappedContinued { onto: origin.clone(), commit: first, resolved: first_new,
            replayed_tip: origin, remaining: vec![bridge, tip] },
    ]);
}

#[test]
fn resolve_zone_replay_rewrites_markers_from_new_tree_on_reconflict() {
    let (git, origin, first, partner, bridge, tip) = bridge_history();
    let log = LogMemory::new(&git);
    let join = JoinMemory::new(&git);
    let fs = Memory::new();
    let folder = Path::new("/repo");
    let a = PathBuf::from("a.txt");
    let b = PathBuf::from("b.txt");
    let original = git.tree_of(&tip).unwrap();
    let a_first = git.write_blob(b"resolved-a-round-two\n").unwrap();
    let b_first = git.write_blob(b"resolved-b-round-two\n").unwrap();
    let a_marked = git.write_blob(b"<<<<<<< replayed\nresolved-a-round-two\n=======\nother\n>>>>>>> tip\n").unwrap();
    let a_final = git.write_blob(b"resolved-a-round-four\n").unwrap();
    let first_tree = git.tree_of_files(&[("a.txt".into(), a_first), ("b.txt".into(), b_first.clone())]).unwrap();
    let conflicted_tree = git.tree_of_files(&[("a.txt".into(), a_marked), ("b.txt".into(), b_first.clone())]).unwrap();
    let final_tree = git.tree_of_files(&[("a.txt".into(), a_final), ("b.txt".into(), b_first)]).unwrap();
    let first_new = git.commit_tree(&first_tree, std::slice::from_ref(&origin), "first resolved\n", None, None).unwrap();
    let bridge_new = git.commit_tree(&git.tree_of(&first_new).unwrap(), &[first_new.clone(), partner],
        "bridge replayed\n", None, None).unwrap();
    let new_tip = git.commit_tree(&final_tree, std::slice::from_ref(&bridge_new), "tip resolved\n", None, None).unwrap();
    let mut paused = pause(&origin, &tip, &original);
    paused.commit = first.clone();
    paused.files = vec![a.clone(), b.clone()];
    paused.remaining = vec![bridge.clone(), tip.clone()];
    let state = pause_zone_replay(&git, &fs, folder, &paused).unwrap();
    let receipts = Receipts(&|_: &Path| false);
    join.set_answer(JoinMemoryAnswer::WriteConflictedFiles(Ok((vec![a.clone(), b.clone()], vec![], vec![]))));
    assert_eq!(resolve_zone_replay(&git, &log, &join, &fs, folder, &original, ACTOR, &receipts, &[]).unwrap().answer,
        ZoneResolved::FilesWritten { written: vec![a.clone(), b.clone()], skipped: vec![], gitlinks: vec![] });
    join.set_answer(JoinMemoryAnswer::ReadMarkedFiles(Ok(vec![])));
    join.set_answer(JoinMemoryAnswer::ContinueLine(Ok(ContinueLine { replay: vec![bridge.clone(), tip.clone()], not_replayed: vec![] })));
    join.set_answer(JoinMemoryAnswer::ResolvedCommitOf(Ok(first_new.clone())));
    let mapped = vec![MappedCommit { source: first.clone(), replayed: first_new.clone() },
        MappedCommit { source: bridge.clone(), replayed: bridge_new.clone() }];
    join.set_answer(JoinMemoryAnswer::ReplayMappedContinued(Ok(Settled { answer: MappedReplay {
        result: ReplayResult::Conflicted { commit: tip.clone(), replayed_tip: bridge_new.clone(), remaining: vec![],
            tree: conflicted_tree.clone(), files: vec![a.clone()] }, mapped: mapped.clone(),
    }, settled: vec![] })));
    let answer = resolve_zone_replay(&git, &log, &join, &fs, folder, &first_tree, ACTOR, &receipts, &[]).unwrap();
    let ZoneResolved::Paused { pause: next, .. } = answer.answer else { panic!("expected second pause") };
    assert_eq!(next.commit, tip);
    assert_eq!(next.replayed_tip, bridge_new);
    assert_eq!(next.files, vec![a.clone()]);
    assert_eq!(next.resolved, vec![a.clone(), b.clone()]);
    assert_eq!(next.tree, conflicted_tree);
    assert_eq!(next.mapped, mapped);
    assert_eq!(git.read_ref("refs/heads/zone/b").unwrap(), Some(tip.clone()));
    assert!(fs.read(&state).unwrap().is_some());
    join.set_answer(JoinMemoryAnswer::WriteConflictedFiles(Ok((vec![a.clone()], vec![], vec![]))));
    assert_eq!(resolve_zone_replay(&git, &log, &join, &fs, folder, &first_tree, ACTOR, &receipts, &[]).unwrap().answer,
        ZoneResolved::FilesWritten { written: vec![a.clone()], skipped: vec![], gitlinks: vec![] });
    join.set_answer(JoinMemoryAnswer::ReadMarkedFiles(Ok(vec![])));
    join.set_answer(JoinMemoryAnswer::ContinueLine(Ok(ContinueLine { replay: vec![], not_replayed: vec![] })));
    join.set_answer(JoinMemoryAnswer::ResolvedCommitOf(Ok(new_tip.clone())));
    join.set_answer(JoinMemoryAnswer::ReplayMappedContinued(Ok(Settled { answer: MappedReplay {
        result: ReplayResult::Clean(new_tip.clone()),
        mapped: vec![MappedCommit { source: tip.clone(), replayed: new_tip.clone() }],
    }, settled: vec![] })));
    let answer = resolve_zone_replay(&git, &log, &join, &fs, folder, &final_tree, ACTOR, &receipts, &[]).unwrap();
    assert_eq!(answer.answer, ZoneResolved::Moved { zone_move: ZoneMove::Moved { zone: "b".into(),
        old: tip.clone(), new: new_tip.clone(), rebase: vec![] }, folder_tree: final_tree.clone(), not_replayed: vec![] });
    assert_eq!(git.read_ref("refs/heads/zone/b").unwrap(), Some(new_tip.clone()));
    assert_eq!(git.read_ref(&format!("refs/wuji/replayed/b/{first}")).unwrap(), Some(first_new.clone()));
    assert_eq!(git.read_ref(&format!("refs/wuji/replayed/b/{bridge}")).unwrap(), Some(bridge_new.clone()));
    assert_eq!(git.read_ref(&format!("refs/wuji/replayed/b/{tip}")).unwrap(), Some(new_tip.clone()));
    assert_eq!(fs.read(&state).unwrap(), None);
    assert_eq!(join.calls(), vec![
        JoinCall::WriteConflictedFiles { folder: folder.to_path_buf(), tree: original, files: vec![a.clone(), b.clone()] },
        JoinCall::ReadMarkedFiles { folder: folder.to_path_buf(), files: vec![a.clone(), b] },
        JoinCall::ContinueLine { commit: first.clone(), remaining: vec![bridge.clone(), tip.clone()], tip: tip.clone() },
        JoinCall::ResolvedCommitOf { commit: first.clone(), replayed_tip: origin.clone(), resolved_tree: first_tree },
        JoinCall::ReplayMappedContinued { onto: origin.clone(), commit: first, resolved: first_new,
            replayed_tip: origin.clone(), remaining: vec![bridge, tip.clone()] },
        JoinCall::WriteConflictedFiles { folder: folder.to_path_buf(), tree: conflicted_tree, files: vec![a.clone()] },
        JoinCall::ReadMarkedFiles { folder: folder.to_path_buf(), files: vec![a] },
        JoinCall::ContinueLine { commit: tip.clone(), remaining: vec![], tip: tip.clone() },
        JoinCall::ResolvedCommitOf { commit: tip.clone(), replayed_tip: bridge_new.clone(), resolved_tree: final_tree },
        JoinCall::ReplayMappedContinued { onto: origin, commit: tip, resolved: new_tip,
            replayed_tip: bridge_new, remaining: vec![] },
    ]);
}
