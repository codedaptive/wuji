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
fn after_publish_rewrites_a_restored_zones_replay_record() {
    let git = GitMemory::new("/repo");
    let log = LogMemory::new(&git);
    let join = JoinMemory::new(&git);
    let base = commit(&git, &[], "base\n");
    let source = commit(&git, &[base.clone()], "land work\n");
    let prior_origin = commit(&git, &[base.clone()], "prior origin\n");
    let prior_replay = commit(&git, &[prior_origin.clone()], "land work\n");
    let c_source = commit(&git, &[base.clone()], "c work\n");
    let c_squash = commit(&git, &[prior_origin], &format!("squash c\n\nWuji-Zone: c\nWuji-Squash-Of: {c_source}\n"));
    let replay = commit(&git, &[c_squash.clone()], "land work\n");
    let land_squash = commit(&git, &[base.clone()], &format!("squash land\n\nWuji-Zone: land\nWuji-Squash-Of: {source}\n"));
    let origin = commit(&git, &[c_squash.clone(), land_squash], "publish land\n");
    let record = format!("refs/wuji/replayed/land/{source}");
    set(&git, "refs/heads/main", &c_squash);
    set(&git, "refs/heads/zone/c", &c_source);
    set(&git, "refs/heads/zone/land", &source);
    set(&git, &record, &prior_replay);
    join.set_answer(JoinMemoryAnswer::ReplayMapped(Ok(Settled { answer: MappedReplay { result: ReplayResult::Clean(replay.clone()),
        mapped: vec![MappedCommit { source: source.clone(), replayed: replay.clone() }] }, settled: vec![] })));
    let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
    let result = after_publish_settling(&git, &log, &join, &refs, &zone("c"), &[zone("land")], "actor", &Receipts(&|_: &Path| false)).unwrap();
    assert_eq!(result[1].answer, ZoneMove::Moved { zone: "land".into(), old: source.clone(), new: replay.clone(), rebase: vec![] });
    assert_eq!(git.read_ref(&record).unwrap(), Some(replay.clone()));
    assert_eq!(git.read_ref("refs/heads/zone/land").unwrap(), Some(replay.clone()));
    assert_eq!(git.read_ref("refs/heads/main").unwrap(), Some(c_squash.clone()));
    set(&git, "refs/heads/main", &origin);
    let result = after_publish_settling(&git, &log, &join, &refs, &zone("land"), &[], "actor", &Receipts(&|_: &Path| false)).unwrap();
    assert_eq!(join.calls(), vec![JoinCall::ReplayMapped {
        base: base.clone(), tip: "refs/heads/zone/land".into(), onto: c_squash.clone(),
    }]);
    assert_eq!(result[0].answer, ZoneMove::Moved { zone: "land".into(), old: replay, new: origin.clone(), rebase: vec![] });
    assert_eq!(git.read_ref(&record).unwrap(), None);
    assert_eq!(git.read_ref("refs/heads/zone/land").unwrap(), Some(origin));
}
