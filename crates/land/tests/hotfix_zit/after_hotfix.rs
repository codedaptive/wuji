// codechi:test zit
use git_memory::GitMemory;
use join_memory::{JoinCall, JoinMemory, JoinMemoryAnswer};
use land::after_hotfix_settling;
use oplog_memory::LogMemory;
use std::path::{Path, PathBuf};
use wuji_api::{GitObjects, GitRefs};
use wuji_types::{
    LandRefs, MappedCommit, MappedReplay, Receipts, RefUpdate, ReplayResult, Settled, ZoneMove, ZoneRequests,
};

fn after_hotfix(conflict: bool) {
    let git = GitMemory::new("/repo");
    let log = LogMemory::new(&git);
    let join = JoinMemory::new(&git);
    let tree = git.tree_of_files(&[]).unwrap();
    let base = git.commit_tree(&tree, &[], "base", None, None).unwrap();
    let origin = git.commit_tree(&tree, &[base.clone()], "hotfix", None, None).unwrap();
    let zone_tip = git.commit_tree(&tree, &[base.clone()], "zone", None, None).unwrap();
    let replayed = git.commit_tree(&tree, &[origin.clone()], "replayed", None, None).unwrap();
    git.update_refs(&[
        RefUpdate { refname: "refs/heads/main".into(), old: None, new: origin.clone() },
        RefUpdate { refname: "refs/heads/zone/land".into(), old: None, new: zone_tip.clone() },
        RefUpdate { refname: "refs/heads/zone/current".into(), old: None, new: origin.clone() },
    ]).unwrap();
    let result = if conflict {
        ReplayResult::Conflicted { commit: zone_tip.clone(), replayed_tip: origin.clone(), remaining: vec![], tree: tree.clone(), files: vec![PathBuf::from("a.txt")] }
    } else { ReplayResult::Clean(replayed.clone()) };
    let mapped = if conflict { vec![] } else { vec![MappedCommit { source: zone_tip.clone(), replayed: replayed.clone() }] };
    join.set_answer(JoinMemoryAnswer::ReplayMapped(Ok(Settled { answer: MappedReplay { result, mapped }, settled: vec![PathBuf::from("receipts.lock")] })));
    let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
    let zones = [ZoneRequests { zone: "land".into(), requests: vec![] }, ZoneRequests { zone: "current".into(), requests: vec![] }];
    let receipts = Receipts(&|p: &Path| p == Path::new("receipts.lock"));
    let moves = after_hotfix_settling(&git, &log, &join, &refs, &zones, "zit@host", &receipts).unwrap();
    assert_eq!(join.calls(), vec![JoinCall::ReplayMapped {
        base: base.clone(), tip: "refs/heads/zone/land".into(), onto: origin.clone(),
    }]);
    assert_eq!(moves.len(), 2);
    assert_eq!(moves[0].settled, vec![PathBuf::from("receipts.lock")]);
    assert_eq!(moves[1].answer, ZoneMove::Current { zone: "current".into(), tip: origin.clone() });
    if conflict {
        assert_eq!(moves[0].answer, ZoneMove::Conflicted { zone: "land".into(), tip: zone_tip.clone(), commit: zone_tip.clone(), files: vec![PathBuf::from("a.txt")] });
        assert_eq!(git.read_ref("refs/heads/zone/land").unwrap(), Some(zone_tip.clone()));
    } else {
        assert_eq!(moves[0].answer, ZoneMove::Moved { zone: "land".into(), old: zone_tip.clone(), new: replayed.clone(), rebase: vec![] });
        assert_eq!(git.read_ref("refs/heads/zone/land").unwrap(), Some(replayed.clone()));
        assert_eq!(git.read_ref(&format!("refs/wuji/replayed/land/{zone_tip}")).unwrap(), Some(replayed));
    }
}

macro_rules! cases {
    ($($name:ident: $conflict:expr);+ $(;)?) => {$ (
        #[test]
        fn $name() { after_hotfix($conflict); }
    )+};
}
cases!(settling_clean: false; settling_conflict: true);
