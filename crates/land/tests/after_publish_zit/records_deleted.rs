// codechi:test zit
use git_memory::GitMemory;
use join_memory::{JoinCall, JoinMemory, JoinMemoryAnswer};
use land::after_publish_settling;
use oplog_memory::LogMemory;
use std::path::Path;
use wuji_api::{GitObjects, GitRefs, LogOps};
use wuji_types::{
    LandRefs, MappedCommit, MappedReplay, Oid, Receipts, RefUpdate, ReplayResult, Settled, UpdateRefsOutcome, ZoneMove,
    ZoneRequests,
};

fn commit(git: &GitMemory, parents: &[Oid], message: &str) -> Oid {
    let tree = git.tree_of_files(&[]).unwrap();
    git.commit_tree(&tree, parents, message, None, None).unwrap()
}

fn set(git: &GitMemory, name: &str, oid: &Oid) {
    assert_eq!(git.update_refs(&[RefUpdate { refname: name.into(), new: oid.clone(), old: None }]).unwrap(), UpdateRefsOutcome::Updated);
}

#[test]
fn after_publish_deletes_behind_records_and_records_the_new_replay() {
    let git = GitMemory::new("/repo");
    let log = LogMemory::new(&git);
    let join = JoinMemory::new(&git);
    let base = commit(&git, &[], "base\n");
    let a1 = commit(&git, &[base.clone()], "first\n");
    let a2 = commit(&git, &[a1.clone()], "second\n");
    let peer = commit(&git, &[base.clone()], "peer\n");
    let r1 = commit(&git, &[peer.clone()], "first\n");
    let r2 = commit(&git, &[r1.clone()], "second\n");
    let tip = commit(&git, &[r2.clone()], "joined\n");
    let squash = commit(&git, &[base], &format!("squash\n\nWuji-Zone: land\nWuji-Squash-Of: {a2}\n"));
    let origin = commit(&git, &[peer, squash], "publish\n");
    let new = commit(&git, &[origin.clone()], "joined\n");
    let r1_name = format!("refs/wuji/replayed/land/{a1}");
    let r2_name = format!("refs/wuji/replayed/land/{a2}");
    let tip_name = format!("refs/wuji/replayed/land/{tip}");
    set(&git, "refs/heads/main", &origin);
    set(&git, "refs/heads/zone/land", &tip);
    set(&git, &r1_name, &r1);
    set(&git, &r2_name, &r2);
    join.set_answer(JoinMemoryAnswer::ReplayMapped(Ok(Settled { answer: MappedReplay {
        result: ReplayResult::Clean(new.clone()), mapped: vec![MappedCommit { source: tip.clone(), replayed: new.clone() }],
    }, settled: vec![] })));
    let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
    let zone = ZoneRequests { zone: "land".into(), requests: vec![] };
    let result = after_publish_settling(&git, &log, &join, &refs, &zone, &[], "actor", &Receipts(&|_: &Path| false)).unwrap();
    assert_eq!(join.calls(), vec![JoinCall::ReplayMapped {
        base: r2.clone(), tip: "refs/heads/zone/land".into(), onto: origin.clone(),
    }]);
    assert_eq!(result[0].answer, ZoneMove::Moved { zone: "land".into(), old: tip, new: new.clone(), rebase: vec![] });
    assert_eq!(git.read_ref("refs/heads/zone/land").unwrap(), Some(new.clone()));
    assert_eq!(git.read_ref(&r1_name).unwrap(), None);
    assert_eq!(git.read_ref(&r2_name).unwrap(), None);
    assert_eq!(git.read_ref(&tip_name).unwrap(), Some(new));
    assert_eq!(git.read_ref("refs/heads/main").unwrap(), Some(origin));
    let done = log.read_op_log().unwrap().records.into_iter().filter(|r| r.kind == "after-publish" && r.phase == wuji_types::OpPhase::Done).collect::<Vec<_>>();
    assert_eq!(done.len(), 1);
    assert_eq!(done[0].moves.len(), 4);
}

#[test]
fn after_publish_deletes_a_stale_record_when_the_zone_is_current() {
    let git = GitMemory::new("/repo");
    let log = LogMemory::new(&git);
    let join = JoinMemory::new(&git);
    let base = commit(&git, &[], "base\n");
    let a1 = commit(&git, &[base.clone()], "first\n");
    let a2 = commit(&git, &[a1.clone()], "second\n");
    let earlier = commit(&git, &[base.clone()], &format!("newer squash\n\nWuji-Zone: land\nWuji-Squash-Of: {a2}\n"));
    let later = commit(&git, &[base], &format!("older squash\n\nWuji-Zone: land\nWuji-Squash-Of: {a1}\n"));
    let origin = commit(&git, &[earlier.clone(), later], "publish\n");
    let rec1 = format!("refs/wuji/replayed/land/{a1}");
    let rec2 = format!("refs/wuji/replayed/land/{a2}");
    set(&git, "refs/heads/main", &origin);
    set(&git, "refs/heads/zone/land", &earlier);
    set(&git, &rec1, &a2);
    set(&git, &rec2, &a2);
    let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
    let zone = ZoneRequests { zone: "land".into(), requests: vec![] };
    let result = after_publish_settling(&git, &log, &join, &refs, &zone, &[], "actor", &Receipts(&|_: &Path| false)).unwrap();
    assert_eq!(result[0].answer, ZoneMove::Current { zone: "land".into(), tip: earlier.clone() });
    assert_eq!(git.read_ref(&rec1).unwrap(), None);
    assert_eq!(git.read_ref(&rec2).unwrap(), Some(a2));
    assert_eq!(git.read_ref("refs/heads/zone/land").unwrap(), Some(earlier));
    assert_eq!(git.read_ref("refs/heads/main").unwrap(), Some(origin));
    let done = log.read_op_log().unwrap().records.into_iter().filter(|r| r.kind == "after-publish" && r.phase == wuji_types::OpPhase::Done).collect::<Vec<_>>();
    assert_eq!(done.len(), 1);
    assert_eq!(done[0].moves.len(), 1);
    assert_eq!(done[0].moves[0].refname, rec1);
}
