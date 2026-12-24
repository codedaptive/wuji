// codechi:test zit
use git_memory::GitMemory;
use join_memory::JoinMemory;
use land::{after_publish_settling, LandRefs, ZoneMove, ZoneRequests};
use oplog_memory::LogMemory;
use std::path::Path;
use wuji_api::{GitObjects, GitRefs};
use wuji_types::{Oid, Receipts, RefUpdate, UpdateRefsOutcome};

fn commit(git: &GitMemory, parents: &[Oid], message: &str) -> Oid {
    let tree = git.tree_of_files(&[]).unwrap();
    git.commit_tree(&tree, parents, message, None, None).unwrap()
}

fn set(git: &GitMemory, name: &str, oid: &Oid) {
    assert_eq!(git.update_refs(&[RefUpdate { refname: name.into(), new: oid.clone(), old: None }]).unwrap(), UpdateRefsOutcome::Updated);
}

#[test]
fn held_record_advances_even_when_the_source_object_is_absent() {
    let git = GitMemory::new("/repo");
    let log = LogMemory::new(&git);
    let join = JoinMemory::new(&git);
    let base = commit(&git, &[], "base\n");
    let peer = commit(&git, &[base.clone()], "peer\n");
    let replay = commit(&git, &[peer.clone()], "replay\n");
    let source = "1111111111111111111111111111111111111111";
    let squash = commit(&git, &[base], &format!("squash\n\nWuji-Zone: land\nWuji-Squash-Of: {source}\n"));
    let origin = commit(&git, &[peer, squash], "publish\n");
    let record = format!("refs/wuji/replayed/land/{source}");
    set(&git, "refs/heads/main", &origin);
    set(&git, "refs/heads/zone/land", &replay);
    set(&git, &record, &replay);
    let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
    let zone = ZoneRequests { zone: "land".into(), requests: vec![] };
    let result = after_publish_settling(&git, &log, &join, &refs, &zone, &[], "actor", &Receipts(&|_: &Path| false)).unwrap();
    assert_eq!(result[0].answer, ZoneMove::Moved { zone: "land".into(), old: replay, new: origin.clone(), rebase: vec![] });
    assert_eq!(git.read_ref("refs/heads/zone/land").unwrap(), Some(origin));
    assert_eq!(git.read_ref(&record).unwrap(), None);
}
