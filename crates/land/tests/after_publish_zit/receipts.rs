// codechi:test zit
use crate::fixture::{commit, publishing_setup, refs, setup, zone, ACTOR};
use join_memory::{JoinCall, JoinMemory, JoinMemoryAnswer};
use land::{after_publish_settling, ZoneMove};
use oplog_memory::LogMemory;
use std::path::{Path, PathBuf};
use wuji_api::{GitObjects, GitRefs};
use wuji_types::{MappedCommit, MappedReplay, Receipts, ReplayResult, Settled};

#[test]
fn after_publish_settling_reports_publishing_zones_later_join() {
    let (git, origin, _, held, tip, record) = publishing_setup();
    let log = LogMemory::new(&git);
    let join = JoinMemory::new(&git);
    let replayed = commit(&git, std::slice::from_ref(&origin), "later replayed\n");
    join.set_answer(JoinMemoryAnswer::ReplayMapped(Ok(Settled { answer: MappedReplay {
        result: ReplayResult::Clean(replayed.clone()),
        mapped: vec![MappedCommit { source: tip.clone(), replayed: replayed.clone() }],
    }, settled: vec![PathBuf::from("receipts.lock")] })));
    let matcher = |path: &Path| path == Path::new("receipts.lock");
    let moves = after_publish_settling(&git, &log, &join, &refs(), &zone("land"), &[], ACTOR,
        &Receipts(&matcher)).unwrap();
    assert_eq!(join.calls(), vec![JoinCall::ReplayMapped {
        base: held.clone(), tip: "refs/heads/zone/land".into(), onto: origin.clone(),
    }]);
    assert_eq!(moves[0].settled, vec![PathBuf::from("receipts.lock")]);
    assert_eq!(moves[0].answer, ZoneMove::Moved { zone: "land".into(), old: tip.clone(),
        new: replayed.clone(), rebase: vec![] });
    assert_eq!(git.read_ref("refs/heads/zone/land").unwrap(), Some(replayed.clone()));
    assert_eq!(git.read_ref(&record).unwrap(), None);
    assert_eq!(git.read_ref(&format!("refs/wuji/replayed/land/{tip}")).unwrap(), Some(replayed));
}

#[test]
fn after_publish_settling_reports_settled_receipts_for_each_replay() {
    for conflict in [false, true] {
        let (git, base, origin, tip) = setup();
        let log = LogMemory::new(&git);
        let join = JoinMemory::new(&git);
        let replayed = commit(&git, std::slice::from_ref(&origin), "replayed\n");
        let result = if conflict {
            ReplayResult::Conflicted { commit: tip.clone(), replayed_tip: origin.clone(), remaining: vec![],
                tree: git.tree_of(&tip).unwrap(), files: vec![PathBuf::from("a.txt")] }
        } else { ReplayResult::Clean(replayed.clone()) };
        let mapped = if conflict { vec![] } else { vec![MappedCommit { source: tip.clone(), replayed: replayed.clone() }] };
        join.set_answer(JoinMemoryAnswer::ReplayMapped(Ok(Settled { answer: MappedReplay { result, mapped },
            settled: vec![PathBuf::from("receipts.lock")] })));
        let matcher = |path: &Path| path == Path::new("receipts.lock");
        let moves = after_publish_settling(&git, &log, &join, &refs(), &zone("land"), &[zone("b")], ACTOR,
            &Receipts(&matcher)).unwrap();
        assert_eq!(join.calls(), vec![JoinCall::ReplayMapped {
            base: base.clone(), tip: "refs/heads/zone/b".into(), onto: origin.clone(),
        }]);
        assert!(moves[0].settled.is_empty());
        assert_eq!(moves[1].settled, vec![PathBuf::from("receipts.lock")]);
        if conflict {
            assert_eq!(moves[1].answer, ZoneMove::Conflicted { zone: "b".into(), tip: tip.clone(),
                commit: tip.clone(), files: vec![PathBuf::from("a.txt")] });
            assert_eq!(git.read_ref("refs/heads/zone/b").unwrap(), Some(tip));
        } else {
            assert_eq!(moves[1].answer, ZoneMove::Moved { zone: "b".into(), old: tip,
                new: replayed.clone(), rebase: vec![] });
            assert_eq!(git.read_ref("refs/heads/zone/b").unwrap(), Some(replayed));
        }
    }
}
