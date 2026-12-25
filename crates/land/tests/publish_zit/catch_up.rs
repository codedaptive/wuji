// codechi:test zit
use crate::fixture::NOT_GUARDED;
use git_memory::GitMemory;
use land::publish_with_push_judged_recorded;
use oplog_memory::LogMemory;
use system_memory::Memory;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs, GitRemote, GitRepo};
use wuji_types::{CheckedPublish, EvidenceRule, LandRefs, PublishAnswer, PublishJudged, PublishOutcome, PushLease, PushRef, RefUpdate};

fn publish_judges_and_catches_up_remote(count: usize, remote_kind: &str) {
        let git = GitMemory::new("/repo");
        let origin = GitMemory::new("/origin");
        git.add_remote("origin", &origin);
        let log = LogMemory::new(&git);
        let fs = Memory::new();
        let tree = git.tree_of_files(&[]).unwrap();
        let base = git.commit_tree(&tree, &[], "base", None, None).unwrap();
        let mut expected = base.clone();
        for n in 0..count {
            expected = git.commit_tree(&tree, &[expected], &format!("unpushed {n}"), None, None).unwrap();
        }
        let new = git.commit_tree(&tree, &[expected.clone()], "squash", None, None).unwrap();
        let divergent = git.commit_tree(&tree, &[base.clone()], "other", None, None).unwrap();
        let remote = match remote_kind { "behind" => Some(base.clone()), "diverged" => Some(divergent), _ => None };
        if let Some(commit) = &remote {
            git.push_labelled("origin", &[PushRef { refname: "refs/heads/main".into(), new: Some(commit.clone()), lease: PushLease::Absent }], None, true).unwrap();
        }
        let updates = [("refs/heads/main", &expected), ("refs/heads/integration", &new), ("refs/wuji/squash/land", &new), ("refs/heads/wuji-top", &base)]
            .map(|(name, oid)| RefUpdate { refname: name.into(), new: oid.clone(), old: None });
        git.update_refs(&updates).unwrap();
        git.put_on_branch(std::path::Path::new("/repo"), "refs/heads/wuji-top", None).unwrap();
        let path = git.common_dir().unwrap().join("wuji/landing.json");
        let state = format!("{{\"change_id\":\"klmnopqrstuvwxyzklmnopqrstuvwxyz\",\"zone\":\"land\",\"squash\":\"{new}\",\"origin_at_start\":\"{expected}\",\"integration\":\"{new}\"}}\n");
        fs.write_whole(&path, state.as_bytes()).unwrap();
        let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
        let rule = EvidenceRule { land: vec![], publish: vec![] };
        let answer = publish_with_push_judged_recorded(&git, &log, NOT_GUARDED, &fs, &refs, "zit@host", true, false, Some(&rule)).unwrap();
        let stood = if remote_kind == "diverged" { PublishJudged::RemoteDiverged { found: remote.clone().unwrap(), expected: expected.clone() } } else { PublishJudged::RemoteBehind { found: remote.clone(), expected: expected.clone() } };
        assert_eq!(answer, stood);
        assert_eq!(origin.read_ref("refs/heads/main").unwrap(), remote);
        assert_eq!(git.read_ref("refs/heads/main").unwrap(), Some(expected.clone()));
        assert_eq!(fs.read(&path).unwrap(), Some(state.clone().into_bytes()));
        let answer = publish_with_push_judged_recorded(&git, &log, NOT_GUARDED, &fs, &refs, "zit@host", true, true, Some(&rule)).unwrap();
        if remote_kind == "diverged" {
            assert_eq!(answer, stood);
            assert_eq!(origin.read_ref("refs/heads/main").unwrap(), remote);
            assert_eq!(fs.read(&path).unwrap(), Some(state.into_bytes()));
        } else {
            assert_eq!(answer, PublishJudged::Checked(CheckedPublish::Done(PublishOutcome { answer: PublishAnswer::Published { origin: new.clone() }, pushed: true })));
            assert_eq!(origin.read_ref("refs/heads/main").unwrap(), Some(new.clone()));
            assert_eq!(git.read_ref("refs/heads/main").unwrap(), Some(new));
            assert_eq!(fs.read(&path).unwrap(), None);
        }
}

macro_rules! cases {
    ($($name:ident: $count:expr, $kind:expr);+ $(;)?) => {$(
        #[test]
        fn $name() { publish_judges_and_catches_up_remote($count, $kind); }
    )+};
}
cases!(
    behind_three: 3, "behind";
    behind_thirty: 30, "behind";
    absent_branch: 3, "absent";
    diverged_branch: 3, "diverged";
);
