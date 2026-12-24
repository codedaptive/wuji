// codechi:test zit
use git_memory::GitMemory;
use join_memory::JoinMemory;
use land::{after_publish_settling, AfterPublishError, LandRefs, ZoneMove, ZoneRequests};
use oplog_memory::LogMemory;
use std::path::Path;
use wuji_api::{GitObjects, GitRefs, LogOps};
use wuji_types::{Oid, Receipts, RefUpdate, UpdateRefsOutcome};

fn commit(git: &GitMemory, parents: &[Oid], message: &str) -> Oid {
    let tree = git.tree_of_files(&[]).unwrap();
    git.commit_tree(&tree, parents, message, None, None).unwrap()
}

fn set(git: &GitMemory, name: &str, oid: &Oid) {
    assert_eq!(git.update_refs(&[RefUpdate { refname: name.into(), new: oid.clone(), old: None }]).unwrap(), UpdateRefsOutcome::Updated);
}

#[test]
fn after_publish_judges_an_older_or_newer_source_against_the_published_one() {
    for superseded in [true, false] {
        let git = GitMemory::new("/repo");
        let log = LogMemory::new(&git);
        let join = JoinMemory::new(&git);
        let base = commit(&git, &[], "base\n");
        let a1 = commit(&git, &[base.clone()], "first\n");
        let a2 = commit(&git, &[a1.clone()], "second\n");
        let (earlier_source, later_source) = if superseded { (&a2, &a1) } else { (&a1, &a2) };
        let earlier = commit(&git, &[base.clone()], &format!("earlier\n\nWuji-Zone: land\nWuji-Squash-Of: {earlier_source}\n"));
        let later = commit(&git, &[base], &format!("later\n\nWuji-Zone: land\nWuji-Squash-Of: {later_source}\n"));
        let origin = commit(&git, &[earlier.clone(), later], "publish\n");
        set(&git, "refs/heads/main", &origin);
        set(&git, "refs/heads/zone/land", &earlier);
        let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
        let zone = ZoneRequests { zone: "land".into(), requests: vec![] };
        let before = log.read_op_log().unwrap().records;
        let result = after_publish_settling(&git, &log, &join, &refs, &zone, &[], "actor", &Receipts(&|_: &Path| false));
        if superseded {
            assert_eq!(result.unwrap()[0].answer, ZoneMove::Current { zone: "land".into(), tip: earlier.clone() });
        } else {
            assert!(matches!(result, Err(AfterPublishError::SquashOfNotInZone { zone, squash_of }) if zone == "land" && squash_of == a2));
        }
        assert_eq!(git.read_ref("refs/heads/zone/land").unwrap(), Some(earlier));
        assert_eq!(git.read_ref("refs/heads/main").unwrap(), Some(origin));
        assert_eq!(log.read_op_log().unwrap().records, before);
    }
}
