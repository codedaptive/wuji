// codechi:test zit
use git_memory::GitMemory;
use join_memory::{JoinCall, JoinMemory, JoinMemoryAnswer};
use land::after_publish_settling;
use oplog_memory::LogMemory;
use std::path::Path;
use wuji_api::{GitObjects, GitRefs};
use wuji_types::{
    LandRefs, MappedCommit, MappedReplay, Oid, Receipts, RefUpdate, ReplayResult, Settled, UpdateRefsOutcome, ZoneMove,
    ZoneRequests,
};

fn commit(git: &GitMemory, parents: &[Oid], message: &str) -> Oid {
    let tree = git.tree_of_files(&[]).unwrap();
    git.commit_tree(&tree, parents, message, None, None).unwrap()
}

fn set(git: &GitMemory, name: &str, oid: &Oid) {
    let update = RefUpdate { refname: name.into(), new: oid.clone(), old: git.read_ref(name).unwrap() };
    assert_eq!(git.update_refs(&[update]).unwrap(), UpdateRefsOutcome::Updated);
}

fn zone(name: &str) -> ZoneRequests { ZoneRequests { zone: name.into(), requests: vec![] } }

#[test]
fn after_publish_records_a_dropped_commit_as_its_onto_and_consumes_both_records() {
    let git = GitMemory::new("/repo");
    let log = LogMemory::new(&git);
    let join = JoinMemory::new(&git);
    let base = commit(&git, &[], "base\n");
    let a1 = commit(&git, &[base.clone()], "first\n");
    let a2 = commit(&git, &[a1.clone()], "second\n");
    let b = commit(&git, &[base.clone()], "peer\n");
    let origin_b = commit(&git, &[base.clone()], &format!("squash b\n\nWuji-Zone: b\nWuji-Squash-Of: {b}\n"));
    let r2 = commit(&git, &[origin_b.clone()], "second\n");
    let squash_a = commit(&git, &[base.clone()], &format!("squash land\n\nWuji-Zone: land\nWuji-Squash-Of: {a2}\n"));
    let origin_a = commit(&git, &[origin_b.clone(), squash_a], "publish land\n");
    set(&git, "refs/heads/main", &origin_b);
    set(&git, "refs/heads/zone/b", &b);
    set(&git, "refs/heads/zone/land", &a2);
    join.set_answer(JoinMemoryAnswer::ReplayMapped(Ok(Settled { answer: MappedReplay { result: ReplayResult::Clean(r2.clone()), mapped: vec![
        MappedCommit { source: a1.clone(), replayed: origin_b.clone() },
        MappedCommit { source: a2.clone(), replayed: r2.clone() },
    ] }, settled: vec![] })));
    let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
    let receipts = Receipts(&|_: &Path| false);
    let moved = after_publish_settling(&git, &log, &join, &refs, &zone("b"), &[zone("land")], "actor", &receipts).unwrap();
    assert_eq!(moved[1].answer, ZoneMove::Moved { zone: "land".into(), old: a2.clone(), new: r2.clone(), rebase: vec![] });
    let rec1 = format!("refs/wuji/replayed/land/{a1}");
    let rec2 = format!("refs/wuji/replayed/land/{a2}");
    assert_eq!(git.read_ref(&rec1).unwrap(), Some(origin_b.clone()));
    assert_eq!(git.read_ref(&rec2).unwrap(), Some(r2.clone()));
    set(&git, "refs/heads/main", &origin_a);
    let moved = after_publish_settling(&git, &log, &join, &refs, &zone("land"), &[], "actor", &receipts).unwrap();
    assert_eq!(join.calls(), vec![JoinCall::ReplayMapped {
        base: base.clone(), tip: "refs/heads/zone/land".into(), onto: origin_b.clone(),
    }]);
    assert_eq!(moved[0].answer, ZoneMove::Moved { zone: "land".into(), old: r2, new: origin_a.clone(), rebase: vec![] });
    assert_eq!(git.read_ref(&rec1).unwrap(), None);
    assert_eq!(git.read_ref(&rec2).unwrap(), None);
    assert_eq!(git.read_ref("refs/heads/zone/land").unwrap(), Some(origin_a));
}
