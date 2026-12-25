// codechi:test zit
use crate::fixture::{commit, refs, setup, zone, ACTOR};
use join_memory::{JoinCall, JoinMemory, JoinMemoryAnswer};
use land::{after_publish_settling, ZoneMove};
use oplog_memory::LogMemory;
use std::path::{Path, PathBuf};
use wuji_api::{GitRefs, LogOps};
use wuji_types::{MappedCommit, MappedReplay, OpenRequest, Receipts, ReplayResult, Settled};

#[test]
fn after_publish_settling_moves_or_reports_conflicted_zones() {
    for conflict in [false, true] {
        let (git, base, origin, tip) = setup();
        let log = LogMemory::new(&git);
        let join = JoinMemory::new(&git);
        let replayed = commit(&git, std::slice::from_ref(&origin), "replayed\n");
        let tree = wuji_api::GitObjects::tree_of(&git, &tip).unwrap();
        let result = if conflict {
            ReplayResult::Conflicted { commit: tip.clone(), replayed_tip: origin.clone(), remaining: vec![],
                tree, files: vec![PathBuf::from("a.txt")] }
        } else {
            ReplayResult::Clean(replayed.clone())
        };
        let mapped = if conflict { vec![] } else { vec![MappedCommit { source: tip.clone(), replayed: replayed.clone() }] };
        join.set_answer(JoinMemoryAnswer::ReplayMapped(Ok(Settled { answer: MappedReplay { result, mapped }, settled: vec![] })));
        let request = OpenRequest { name: "r1".into(), base: tip.clone(), tip: tip.clone() };
        let mut other = zone("b");
        other.requests.push(request.clone());
        let result = after_publish_settling(&git, &log, &join, &refs(), &zone("land"), &[other.clone()], ACTOR,
            &Receipts(&|_: &Path| false)).unwrap();
        assert_eq!(result[0].answer, ZoneMove::Current { zone: "land".into(), tip: origin.clone() });
        if conflict {
            assert_eq!(result[1].answer, ZoneMove::Conflicted { zone: "b".into(), tip: tip.clone(),
                commit: tip.clone(), files: vec![PathBuf::from("a.txt")] });
            assert_eq!(git.read_ref("refs/heads/zone/b").unwrap(), Some(tip.clone()));
        } else {
            assert_eq!(result[1].answer, ZoneMove::Moved { zone: "b".into(), old: tip.clone(),
                new: replayed.clone(), rebase: vec![request] });
            assert_eq!(git.read_ref("refs/heads/zone/b").unwrap(), Some(replayed.clone()));
            assert_eq!(git.read_ref(&format!("refs/wuji/replayed/b/{tip}")).unwrap(), Some(replayed.clone()));
            let before = log.read_op_log().unwrap().records;
            let repeat = after_publish_settling(&git, &log, &join, &refs(), &zone("land"), &[other], ACTOR,
                &Receipts(&|_: &Path| false)).unwrap();
            assert_eq!(repeat[1].answer, ZoneMove::Current { zone: "b".into(), tip: replayed });
            assert_eq!(log.read_op_log().unwrap().records, before);
        }
        assert_eq!(join.calls(), vec![JoinCall::ReplayMapped {
            base: base.clone(), tip: "refs/heads/zone/b".into(), onto: origin.clone(),
        }]);
        assert_eq!(git.read_ref("refs/heads/main").unwrap(), Some(origin));
    }
}
