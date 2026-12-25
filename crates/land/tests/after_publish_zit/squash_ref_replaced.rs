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
    assert_eq!(git.update_refs(&[RefUpdate { refname: name.into(), new: oid.clone(), old: None }]).unwrap(), UpdateRefsOutcome::Updated);
}

#[test]
fn after_publish_uses_the_older_squash_after_its_ref_was_replaced() {
    let git = GitMemory::new("/repo");
    let log = LogMemory::new(&git);
    let join = JoinMemory::new(&git);
    let base = commit(&git, &[], "base\n");
    let a1 = commit(&git, &[base.clone()], "first\n");
    let a2 = commit(&git, &[a1.clone()], "second\n");
    let peer = commit(&git, &[base.clone()], "peer\n");
    let r1 = commit(&git, &[peer.clone()], "first\n");
    let r2 = commit(&git, &[r1.clone()], "second\n");
    let older = commit(&git, &[base.clone()], &format!("older\n\nWuji-Zone: land\nWuji-Squash-Of: {a1}\n"));
    let newer = commit(&git, &[base], &format!("newer\n\nWuji-Zone: land\nWuji-Squash-Of: {a2}\n"));
    let origin = commit(&git, &[peer, older], "publish\n");
    let new = commit(&git, &[origin.clone()], "second\n");
    let rec1 = format!("refs/wuji/replayed/land/{a1}");
    let rec2 = format!("refs/wuji/replayed/land/{a2}");
    let replay_rec = format!("refs/wuji/replayed/land/{r2}");
    set(&git, "refs/heads/main", &origin);
    set(&git, "refs/heads/zone/land", &r2);
    set(&git, "refs/wuji/squash/land", &newer);
    set(&git, &rec1, &r1);
    set(&git, &rec2, &r2);
    join.set_answer(JoinMemoryAnswer::ReplayMapped(Ok(Settled { answer: MappedReplay { result: ReplayResult::Clean(new.clone()),
        mapped: vec![MappedCommit { source: r2.clone(), replayed: new.clone() }] }, settled: vec![] })));
    let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
    let zone = ZoneRequests { zone: "land".into(), requests: vec![] };
    let result = after_publish_settling(&git, &log, &join, &refs, &zone, &[], "actor", &Receipts(&|_: &Path| false)).unwrap();
    assert_eq!(join.calls(), vec![JoinCall::ReplayMapped {
        base: r1.clone(), tip: "refs/heads/zone/land".into(), onto: origin.clone(),
    }]);
    assert_eq!(result[0].answer, ZoneMove::Moved { zone: "land".into(), old: r2, new: new.clone(), rebase: vec![] });
    assert_eq!(git.read_ref(&rec1).unwrap(), None);
    assert_eq!(git.read_ref(&rec2).unwrap(), Some(new.clone()));
    assert_eq!(git.read_ref(&replay_rec).unwrap(), Some(new.clone()));
    assert_eq!(git.read_ref("refs/heads/zone/land").unwrap(), Some(new));
    assert_eq!(git.read_ref("refs/heads/main").unwrap(), Some(origin));
}
