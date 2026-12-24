// codechi:test zit
use git_memory::GitMemory;
use join_memory::JoinMemory;
use land::{after_publish_settling, LandRefs, ZoneMove, ZoneRequests};
use oplog_memory::LogMemory;
use std::path::Path;
use wuji_api::{GitObjects, GitRefs, LogOps};
use wuji_types::{Oid, Receipts, RefUpdate, UpdateRefsOutcome};

fn commit(git: &GitMemory, parents: &[Oid], message: &str) -> Oid {
    let tree = git.tree_of_files(&[]).unwrap();
    git.commit_tree(&tree, parents, message, None, None).unwrap()
}

fn set(git: &GitMemory, name: &str, oid: &Oid) {
    let update = RefUpdate { refname: name.into(), new: oid.clone(), old: git.read_ref(name).unwrap() };
    assert_eq!(git.update_refs(&[update]).unwrap(), UpdateRefsOutcome::Updated);
}

#[test]
fn after_publish_consumes_the_replay_record_and_a_repeat_is_current() {
    let git = GitMemory::new("/repo");
    let log = LogMemory::new(&git);
    let join = JoinMemory::new(&git);
    let base = commit(&git, &[], "base\n");
    let source = commit(&git, &[base.clone()], "source\n");
    let peer = commit(&git, &[base.clone()], "peer\n");
    let replay = commit(&git, &[peer.clone()], "source\n");
    let squash = commit(&git, &[base], &format!("squash\n\nWuji-Zone: land\nWuji-Squash-Of: {source}\n"));
    let origin = commit(&git, &[peer, squash], "publish\n");
    let record = format!("refs/wuji/replayed/land/{source}");
    set(&git, "refs/heads/main", &origin);
    set(&git, "refs/heads/zone/land", &replay);
    set(&git, &record, &replay);
    let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
    let zone = ZoneRequests { zone: "land".into(), requests: vec![] };
    let receipts = Receipts(&|_: &Path| false);
    let first = after_publish_settling(&git, &log, &join, &refs, &zone, &[], "actor", &receipts).unwrap();
    assert_eq!(first[0].answer, ZoneMove::Moved { zone: "land".into(), old: replay, new: origin.clone(), rebase: vec![] });
    assert_eq!(git.read_ref(&record).unwrap(), None);
    assert_eq!(git.read_ref("refs/heads/zone/land").unwrap(), Some(origin.clone()));
    let records = log.read_op_log().unwrap().records;
    let again = after_publish_settling(&git, &log, &join, &refs, &zone, &[], "actor", &receipts).unwrap();
    assert_eq!(again[0].answer, ZoneMove::Current { zone: "land".into(), tip: origin.clone() });
    assert_eq!(log.read_op_log().unwrap().records, records);
    assert_eq!(git.read_ref("refs/heads/main").unwrap(), Some(origin));
}
