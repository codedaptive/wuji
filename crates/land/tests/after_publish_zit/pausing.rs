// codechi:test zit
use crate::fixture::{commit, pause, publishing_setup, refs, set_ref, setup, zone, ACTOR};
use join_memory::{JoinCall, JoinMemory, JoinMemoryAnswer};
use land::{after_publish_pausing, pause_zone_replay};
use oplog_memory::LogMemory;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use system_memory::Memory;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs, GitRepo};
use wuji_types::{MappedCommit, MappedReplay, Receipts, RefMove, ReplayResult, Settled, ZoneMove};

#[test]
fn after_publish_pausing_keeps_conflicted_zone_and_returns_pause() {
    for conflict in [true, false] {
        let (git, base, origin, tip) = setup();
        let log = LogMemory::new(&git);
        let join = JoinMemory::new(&git);
        let tree = git.tree_of(&tip).unwrap();
        let replayed = commit(&git, std::slice::from_ref(&origin), "replayed\n");
        let result = if conflict {
            ReplayResult::Conflicted { commit: tip.clone(), replayed_tip: origin.clone(), remaining: vec![],
                tree: tree.clone(), files: vec![PathBuf::from("a.txt")] }
        } else { ReplayResult::Clean(replayed.clone()) };
        let mapped = if conflict { vec![] } else { vec![MappedCommit { source: tip.clone(), replayed: replayed.clone() }] };
        join.set_answer(JoinMemoryAnswer::ReplayMapped(Ok(Settled { answer: MappedReplay { result, mapped }, settled: vec![] })));
        let (moves, pauses) = after_publish_pausing(&git, &log, &join, &refs(), &zone("land"), &[zone("b")],
            ACTOR, &Receipts(&|_: &Path| false)).unwrap();
        assert_eq!(join.calls(), vec![JoinCall::ReplayMapped {
            base: base.clone(), tip: "refs/heads/zone/b".into(), onto: origin.clone(),
        }]);
        if conflict {
            assert_eq!(moves[1].answer, ZoneMove::Conflicted { zone: "b".into(), tip: tip.clone(),
                commit: tip.clone(), files: vec![PathBuf::from("a.txt")] });
            assert_eq!(pauses, vec![pause(&origin, &tip, &tree)]);
            assert_eq!(git.read_ref("refs/heads/zone/b").unwrap(), Some(tip));
        } else {
            assert!(pauses.is_empty());
            assert_eq!(moves[1].answer, ZoneMove::Moved { zone: "b".into(), old: tip.clone(), new: replayed.clone(), rebase: vec![] });
            assert!(moves[1].settled.is_empty());
            assert_eq!(git.read_ref("refs/heads/zone/b").unwrap(), Some(replayed.clone()));
            assert_eq!(git.read_ref(&format!("refs/wuji/replayed/b/{tip}")).unwrap(), Some(replayed));
        }
    }
}

#[test]
fn after_publish_pausing_keeps_earlier_mapping_and_remaining_commits() {
    let (git, base, origin, first) = setup();
    let second = commit(&git, std::slice::from_ref(&first), "second\n");
    let tip = commit(&git, std::slice::from_ref(&second), "third\n");
    set_ref(&git, "refs/heads/zone/b", &tip);
    let replayed = commit(&git, std::slice::from_ref(&origin), "first replayed\n");
    let tree = git.tree_of(&tip).unwrap();
    let log = LogMemory::new(&git);
    let join = JoinMemory::new(&git);
    join.set_answer(JoinMemoryAnswer::ReplayMapped(Ok(Settled { answer: MappedReplay {
        result: ReplayResult::Conflicted { commit: second.clone(), replayed_tip: replayed.clone(),
            remaining: vec![tip.clone()], tree: tree.clone(), files: vec![PathBuf::from("a.txt")] },
        mapped: vec![MappedCommit { source: first.clone(), replayed: replayed.clone() }],
    }, settled: vec![] })));
    let (moves, pauses) = after_publish_pausing(&git, &log, &join, &refs(), &zone("land"), &[zone("b")],
        ACTOR, &Receipts(&|_: &Path| false)).unwrap();
    assert_eq!(join.calls(), vec![JoinCall::ReplayMapped {
        base: base.clone(), tip: "refs/heads/zone/b".into(), onto: origin.clone(),
    }]);
    assert_eq!(moves[1].answer, ZoneMove::Conflicted { zone: "b".into(), tip: tip.clone(),
        commit: second.clone(), files: vec![PathBuf::from("a.txt")] });
    let mut expected = pause(&origin, &tip, &tree);
    expected.commit = second;
    expected.replayed_tip = replayed.clone();
    expected.remaining = vec![tip.clone()];
    expected.mapped = vec![MappedCommit { source: first.clone(), replayed: replayed.clone() }];
    expected.writes = vec![RefMove { refname: format!("refs/wuji/replayed/b/{first}"), old: None, new: replayed }];
    assert_eq!(pauses, vec![expected]);
    assert_eq!(git.read_ref("refs/heads/zone/b").unwrap(), Some(tip));
    assert_eq!(git.read_ref(&format!("refs/wuji/replayed/b/{first}")).unwrap(), None);
}

#[test]
fn after_publish_pausing_preserves_publishing_records_on_conflict() {
    let (git, origin, _, held, tip, record) = publishing_setup();
    let log = LogMemory::new(&git);
    let join = JoinMemory::new(&git);
    let tree = git.tree_of(&tip).unwrap();
    join.set_answer(JoinMemoryAnswer::ReplayMapped(Ok(Settled { answer: MappedReplay {
        result: ReplayResult::Conflicted { commit: tip.clone(), replayed_tip: origin.clone(), remaining: vec![],
            tree: tree.clone(), files: vec![PathBuf::from("a.txt")] }, mapped: vec![],
    }, settled: vec![] })));
    let (moves, pauses) = after_publish_pausing(&git, &log, &join, &refs(), &zone("land"), &[],
        ACTOR, &Receipts(&|_: &Path| false)).unwrap();
    assert_eq!(join.calls(), vec![JoinCall::ReplayMapped {
        base: held.clone(), tip: "refs/heads/zone/land".into(), onto: origin.clone(),
    }]);
    assert_eq!(moves[0].answer, ZoneMove::Conflicted { zone: "land".into(), tip: tip.clone(),
        commit: tip.clone(), files: vec![PathBuf::from("a.txt")] });
    let mut expected = pause(&origin, &tip, &tree);
    expected.zone = "land".into();
    expected.deletes = vec![RefMove { refname: record.clone(), old: Some(held.clone()),
        new: wuji_types::Oid::parse("0000000000000000000000000000000000000000").unwrap() }];
    assert_eq!(pauses, vec![expected]);
    assert_eq!(git.read_ref(&record).unwrap(), Some(held));
    assert_eq!(git.read_ref("refs/heads/zone/land").unwrap(), Some(tip));
}

#[test]
fn pause_zone_replay_writes_and_replaces_state_in_linked_worktree() {
    let (git, _, origin, tip) = setup();
    let fs = Arc::new(Memory::new());
    let git = git.with_files(fs.clone());
    let folder = Path::new("/linked/zone");
    git.worktree_add(folder, &tip, None).unwrap();
    let admin = git.worktree_list().unwrap().into_iter()
        .find(|worktree| worktree.path == folder).unwrap().admin_dir.unwrap();
    assert_eq!(admin, PathBuf::from("/repo/.git/worktrees/zone"));
    assert_eq!(git.at(folder).git_dir(folder).unwrap(), admin);
    let tree = git.tree_of(&tip).unwrap();
    let mut paused = pause(&origin, &tip, &tree);
    let state = PathBuf::from("/repo/.git/worktrees/zone/wuji-zone-replay.json");
    assert_eq!(pause_zone_replay(&git, fs.as_ref(), folder, &paused).unwrap(), state);
    let expected = format!(concat!("{{\"zone\":\"b\",\"tip\":\"{}\",\"origin\":\"{}\",\"commit\":\"{}\",",
        "\"replayed_tip\":\"{}\",\"tree\":\"{}\",\"files\":[\"a.txt\"],\"resolved\":[],\"remaining\":[],",
        "\"mapped\":[],\"deletes\":[],\"writes\":[],\"files_written\":false}}\n"), tip, origin, tip, origin, tree);
    assert_eq!(fs.read(&state).unwrap(), Some(expected.as_bytes().to_vec()));
    assert_eq!(fs.read(Path::new("/repo/.git/wuji-zone-replay.json")).unwrap(), None);
    paused.zone = "other".into();
    assert_eq!(pause_zone_replay(&git, fs.as_ref(), folder, &paused).unwrap(), state);
    assert_eq!(fs.read(&state).unwrap(), Some(expected.replacen("\"zone\":\"b\"", "\"zone\":\"other\"", 1).into_bytes()));
}

#[test]
fn pause_zone_replay_writes_and_replaces_state() {
    let (git, _, origin, tip) = setup();
    let fs = Memory::new();
    let tree = git.tree_of(&tip).unwrap();
    let mut paused = pause(&origin, &tip, &tree);
    let folder = Path::new("/repo");
    let path = pause_zone_replay(&git, &fs, folder, &paused).unwrap();
    assert_eq!(path, PathBuf::from("/repo/.git/wuji-zone-replay.json"));
    let expected = format!(concat!("{{\"zone\":\"b\",\"tip\":\"{}\",\"origin\":\"{}\",\"commit\":\"{}\",",
        "\"replayed_tip\":\"{}\",\"tree\":\"{}\",\"files\":[\"a.txt\"],\"resolved\":[],\"remaining\":[],",
        "\"mapped\":[],\"deletes\":[],\"writes\":[],\"files_written\":false}}\n"), tip, origin, tip, origin, tree);
    assert_eq!(fs.read(&path).unwrap(), Some(expected.as_bytes().to_vec()));
    paused.zone = "other".into();
    assert_eq!(pause_zone_replay(&git, &fs, folder, &paused).unwrap(), path);
    assert_eq!(fs.read(&path).unwrap(), Some(expected.replacen("\"zone\":\"b\"", "\"zone\":\"other\"", 1).into_bytes()));
}
