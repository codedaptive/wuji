// codechi:test zit
use git_memory::GitMemory;
use land::publish_hotfix_recorded;
use oplog_memory::LogMemory;
use system_memory::Memory;
use wuji_api::{FileSystem, GitObjects, GitRefs, GitRemote, GitRepo, LogOps};
use wuji_types::{
    HotfixJudged, LandRefs, PushLease, PushRef, RefUpdate,
};

#[test]
fn wrong_parent() {
    let git = GitMemory::new("/repo");
    let remote = GitMemory::new("/remote");
    git.add_remote("origin", &remote);
    let log = LogMemory::new(&git);
    let fs = Memory::new();
    let tree = git.tree_of_files(&[]).unwrap();
    let base = git.commit_tree(&tree, &[], "base", None, None).unwrap();
    let parent = git.commit_tree(&tree, std::slice::from_ref(&base), "hotfix", None, None).unwrap();
    let hotfix = git.commit_tree(&tree, std::slice::from_ref(&parent), "other", None, None).unwrap();
    git.update_refs(&[
        RefUpdate { refname: "refs/heads/main".into(), old: None, new: base.clone() },
        RefUpdate { refname: "refs/heads/integration".into(), old: None, new: base.clone() },
    ]).unwrap();
    git.push_labelled("origin", &[PushRef { refname: "refs/heads/main".into(), new: Some(base.clone()), lease: PushLease::Absent }], None, true).unwrap();
    let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
    let origin: Option<(&GitMemory, &LogMemory<'_, GitMemory>)> = None;
    assert_eq!(publish_hotfix_recorded(&git, &log, origin, &fs, &refs, "zit@host", true, false, &hotfix).unwrap(),
        HotfixJudged::NotOnOrigin { parents: vec![parent], origin: base.clone() });
    assert_eq!(git.read_ref("refs/heads/main").unwrap(), Some(base.clone()));
    assert_eq!(git.read_ref("refs/heads/integration").unwrap(), Some(base.clone()));
    assert_eq!(remote.read_ref("refs/heads/main").unwrap(), Some(base));
    assert_eq!(fs.read(&git.common_dir().unwrap().join("wuji/landing.json")).unwrap(), None);
    let records = log.read_op_log().unwrap().records;
    assert!(records.iter().all(|r| r.kind != "publish-push"));
}
