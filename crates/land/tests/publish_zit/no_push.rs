// codechi:test zit
use crate::fixture::NOT_GUARDED;
use git_memory::GitMemory;
use land::publish_with_push_judged_recorded;
use oplog_memory::LogMemory;
use system_memory::Memory;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs, GitRepo, LogOps};
use wuji_types::{CheckedPublish, EvidenceRule, LandRefs, PublishAnswer, PublishJudged, PublishOutcome, RefUpdate};

fn publish_without_push_advances_or_cleans_up(already_advanced: bool) {
        let git = GitMemory::new("/repo");
        let log = LogMemory::new(&git);
        let fs = Memory::new();
        let tree = git.tree_of_files(&[]).unwrap();
        let base = git.commit_tree(&tree, &[], "base", None, None).unwrap();
        let new = git.commit_tree(&tree, &[base.clone()], "squash", None, None).unwrap();
        let main = if already_advanced { &new } else { &base };
        let updates = [("refs/heads/main", main), ("refs/heads/integration", &new), ("refs/wuji/squash/land", &new), ("refs/heads/wuji-top", &base)]
            .map(|(name, oid)| RefUpdate { refname: name.into(), new: oid.clone(), old: None });
        git.update_refs(&updates).unwrap();
        git.put_on_branch(std::path::Path::new("/repo"), "refs/heads/wuji-top", None).unwrap();
        let path = git.common_dir().unwrap().join("wuji/landing.json");
        let state = format!("{{\"change_id\":\"klmnopqrstuvwxyzklmnopqrstuvwxyz\",\"zone\":\"land\",\"squash\":\"{new}\",\"origin_at_start\":\"{base}\",\"integration\":\"{new}\"}}\n");
        fs.write_whole(&path, state.as_bytes()).unwrap();
        let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
        let rule = EvidenceRule { land: vec![], publish: vec![] };
        let answer = publish_with_push_judged_recorded(&git, &log, NOT_GUARDED, &fs, &refs, "zit@host", false, false, Some(&rule)).unwrap();
        assert_eq!(answer, PublishJudged::Checked(CheckedPublish::Done(PublishOutcome { answer: PublishAnswer::Published { origin: new.clone() }, pushed: false })));
        assert_eq!(git.read_ref("refs/heads/main").unwrap(), Some(new));
        assert_eq!(git.read_ref("refs/wuji/squash/land").unwrap(), None);
        assert_eq!(fs.read(&path).unwrap(), None);
        assert!(log.read_op_log().unwrap().records.iter().all(|record| record.kind != "publish-push"));
        let answer = publish_with_push_judged_recorded(&git, &log, NOT_GUARDED, &fs, &refs, "zit@host", false, false, Some(&rule)).unwrap();
        assert_eq!(answer, PublishJudged::Checked(CheckedPublish::Done(PublishOutcome { answer: PublishAnswer::NothingToPublish, pushed: false })));
}

macro_rules! cases {
    ($($name:ident: $advanced:expr),+ $(,)?) => {$(
        #[test]
        fn $name() { publish_without_push_advances_or_cleans_up($advanced); }
    )+};
}
cases!(push_off_advances: false, push_off_cleans_up: true);

#[test]
fn push_off_backs_out_onto_moved_local_origin() {
    let git = GitMemory::new("/repo");
    let log = LogMemory::new(&git);
    let fs = Memory::new();
    let tree = git.tree_of_files(&[]).unwrap();
    let base = git.commit_tree(&tree, &[], "base", None, None).unwrap();
    let new = git.commit_tree(&tree, &[base.clone()], "squash", None, None).unwrap();
    let moved = git.commit_tree(&tree, &[base.clone()], "local", None, None).unwrap();
    let updates = [("refs/heads/main", &moved), ("refs/heads/integration", &new), ("refs/wuji/squash/land", &new), ("refs/heads/wuji-top", &base)]
        .map(|(name, oid)| RefUpdate { refname: name.into(), new: oid.clone(), old: None });
    git.update_refs(&updates).unwrap();
    git.put_on_branch(std::path::Path::new("/repo"), "refs/heads/wuji-top", None).unwrap();
    let path = git.common_dir().unwrap().join("wuji/landing.json");
    let state = format!("{{\"change_id\":\"klmnopqrstuvwxyzklmnopqrstuvwxyz\",\"zone\":\"land\",\"squash\":\"{new}\",\"origin_at_start\":\"{base}\",\"integration\":\"{new}\"}}\n");
    fs.write_whole(&path, state.as_bytes()).unwrap();
    let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
    let rule = EvidenceRule { land: vec![], publish: vec![] };
    let answer = publish_with_push_judged_recorded(&git, &log, NOT_GUARDED, &fs, &refs, "zit@host", false, false, Some(&rule)).unwrap();
    assert_eq!(answer, PublishJudged::Checked(CheckedPublish::Done(PublishOutcome { answer: PublishAnswer::OriginMoved { found: moved.clone() }, pushed: false })));
    assert_eq!(git.read_ref("refs/heads/main").unwrap(), Some(moved.clone()));
    assert_eq!(git.read_ref("refs/heads/integration").unwrap(), Some(moved));
    assert_eq!(git.read_ref("refs/wuji/squash/land").unwrap(), Some(new));
    assert_eq!(fs.read(&path).unwrap(), None);
    assert!(log.read_op_log().unwrap().records.iter().all(|record| record.kind != "publish-push"));
}
