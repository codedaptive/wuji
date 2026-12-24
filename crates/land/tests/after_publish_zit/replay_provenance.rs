// codechi:test zit
use git_memory::GitMemory;
use join_memory::JoinMemory;
use land::{after_publish_settling, AfterPublishError, LandRefs, ZoneMove, ZoneRequests};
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
fn after_publish_uses_replay_provenance_not_matching_metadata() {
    for held in [true, false] {
        let git = GitMemory::new("/repo");
        let log = LogMemory::new(&git);
        let join = JoinMemory::new(&git);
        let base = commit(&git, &[], "base\n");
        let first = commit(&git, &[base.clone()], "same\n");
        let source = commit(&git, &[first], "same\n");
        let peer = commit(&git, &[base.clone()], "peer\n");
        let replay1 = commit(&git, &[peer.clone()], "same\n");
        let replay2 = commit(&git, &[replay1], "same\n");
        let resaved = commit(&git, &[peer.clone()], "same\n");
        let tip = if held { replay2.clone() } else { resaved };
        let squash = commit(&git, &[base], &format!("squash\n\nWuji-Zone: land\nWuji-Squash-Of: {source}\n"));
        let origin = commit(&git, &[peer, squash], "publish\n");
        set(&git, "refs/heads/main", &origin);
        set(&git, "refs/heads/zone/land", &tip);
        set(&git, &format!("refs/wuji/replayed/land/{source}"), &replay2);
        let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
        let zone = ZoneRequests { zone: "land".into(), requests: vec![] };
        let result = after_publish_settling(&git, &log, &join, &refs, &zone, &[], "actor", &Receipts(&|_: &Path| false));
        if held {
            assert_eq!(result.unwrap()[0].answer, ZoneMove::Moved { zone: "land".into(), old: tip, new: origin.clone(), rebase: vec![] });
            assert_eq!(git.read_ref("refs/heads/zone/land").unwrap(), Some(origin));
        } else {
            assert!(matches!(result, Err(AfterPublishError::SquashOfNotInZone { zone, squash_of }) if zone == "land" && squash_of == source));
            assert_eq!(git.read_ref("refs/heads/zone/land").unwrap(), Some(tip));
        }
    }
}
