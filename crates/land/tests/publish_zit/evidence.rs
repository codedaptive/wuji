// codechi:test zit
use crate::fixture::NOT_GUARDED;
use git_memory::GitMemory;
use land::{publish_with_push_judged_recorded, record_evidence};
use oplog_memory::LogMemory;
use system_memory::Memory;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs, GitRemote, GitRepo};
use wuji_types::{CheckedPublish, EvidenceRule, LandRefs, PublishAnswer, PublishJudged, PublishOutcome, PushLease, PushRef, RecordEvidenceAnswer, RefUpdate};

fn publish_checks_the_rule_and_evidence(present: Option<&str>, expected_missing: Option<&[&str]>) {
        let git = GitMemory::new("/repo");
        let log = LogMemory::new(&git);
        let fs = Memory::new();
        let tree = git.tree_of_files(&[]).unwrap();
        let base = git.commit_tree(&tree, &[], "base", None, None).unwrap();
        let new = git.commit_tree(&tree, &[base.clone()], "squash", None, None).unwrap();
        let updates = [("refs/heads/main", &base), ("refs/heads/integration", &new), ("refs/wuji/squash/land", &new), ("refs/heads/wuji-top", &base)]
            .map(|(name, oid)| RefUpdate { refname: name.into(), new: oid.clone(), old: None });
        git.update_refs(&updates).unwrap();
        git.put_on_branch(std::path::Path::new("/repo"), "refs/heads/wuji-top", None).unwrap();
        let path = git.common_dir().unwrap().join("wuji/landing.json");
        let state = format!("{{\"change_id\":\"klmnopqrstuvwxyzklmnopqrstuvwxyz\",\"zone\":\"land\",\"squash\":\"{new}\",\"origin_at_start\":\"{base}\",\"integration\":\"{new}\"}}\n");
        fs.write_whole(&path, state.as_bytes()).unwrap();
        let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
        let rule = EvidenceRule { land: vec!["approval".into()], publish: vec!["ccjin-proven".into()] };
        assert_eq!(publish_with_push_judged_recorded(&git, &log, NOT_GUARDED, &fs, &refs, "zit@host", false, false, None).unwrap(), PublishJudged::Checked(CheckedPublish::NoRule));
        for name in ["approval", "ccjin-proven"] {
            if present == Some(name) || present == Some("both") {
                assert!(matches!(record_evidence(&git, &log, name, &new, "zit@host", "", None).unwrap(), RecordEvidenceAnswer::Recorded { .. }));
            }
        }
        let answer = publish_with_push_judged_recorded(&git, &log, NOT_GUARDED, &fs, &refs, "zit@host", false, false, Some(&rule)).unwrap();
        match expected_missing {
            Some(names) => {
                assert_eq!(answer, PublishJudged::Checked(CheckedPublish::EvidenceMissing { commit: new.clone(), names: names.iter().map(|name| name.to_string()).collect() }));
                assert_eq!(git.read_ref("refs/heads/main").unwrap(), Some(base));
                assert_eq!(fs.read(&path).unwrap(), Some(state.into_bytes()));
            }
            None => {
                assert_eq!(answer, PublishJudged::Checked(CheckedPublish::Done(PublishOutcome { answer: PublishAnswer::Published { origin: new.clone() }, pushed: false })));
                assert_eq!(git.read_ref("refs/heads/main").unwrap(), Some(new));
                assert_eq!(fs.read(&path).unwrap(), None);
            }
        }
}

macro_rules! cases {
    ($($name:ident: $present:expr, $missing:expr);+ $(;)?) => {$(
        #[test]
        fn $name() { publish_checks_the_rule_and_evidence($present, $missing); }
    )+};
}
cases!(
    neither_record: None, Some(&["ccjin-proven", "approval"]);
    approval_only: Some("approval"), Some(&["ccjin-proven"]);
    proof_only: Some("ccjin-proven"), Some(&["approval"]);
    both_records: Some("both"), None;
);

fn moved_origin_evidence(has_evidence: bool) {
    let git = GitMemory::new("/repo");
    let origin = GitMemory::new("/origin");
    git.add_remote("origin", &origin);
    let log = LogMemory::new(&git);
    let origin_log = LogMemory::new(&origin);
    let fs = Memory::new();
    let tree = git.tree_of_files(&[]).unwrap();
    let base = git.commit_tree(&tree, &[], "base", None, None).unwrap();
    let new = git.commit_tree(&tree, &[base.clone()], "squash", None, None).unwrap();
    let moved = git.commit_tree(&tree, &[base.clone()], "other", None, None).unwrap();
    git.push_labelled("origin", &[PushRef { refname: "refs/heads/main".into(), new: Some(moved.clone()), lease: PushLease::Absent }], None, true).unwrap();
    let updates = [("refs/heads/main", &base), ("refs/heads/integration", &new), ("refs/wuji/squash/land", &new), ("refs/heads/wuji-top", &base)]
        .map(|(name, oid)| RefUpdate { refname: name.into(), new: oid.clone(), old: None });
    git.update_refs(&updates).unwrap();
    git.put_on_branch(std::path::Path::new("/repo"), "refs/heads/wuji-top", None).unwrap();
    let path = git.common_dir().unwrap().join("wuji/landing.json");
    let state = format!("{{\"change_id\":\"klmnopqrstuvwxyzklmnopqrstuvwxyz\",\"zone\":\"land\",\"squash\":\"{new}\",\"origin_at_start\":\"{base}\",\"integration\":\"{new}\"}}\n");
    fs.write_whole(&path, state.as_bytes()).unwrap();
    let evidence_ref = format!("refs/wuji/evidence/{moved}/ccjin-proven");
    if has_evidence {
        assert!(matches!(record_evidence(&origin, &origin_log, "ccjin-proven", &moved, "other@host", "", None).unwrap(), RecordEvidenceAnswer::Recorded { .. }));
    }
    let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
    let rule = EvidenceRule { land: vec!["approval".into()], publish: vec!["ccjin-proven".into()] };
    let answer = publish_with_push_judged_recorded(&git, &log, NOT_GUARDED, &fs, &refs, "zit@host", true, false, Some(&rule)).unwrap();
    if has_evidence {
        assert_eq!(answer, PublishJudged::Checked(CheckedPublish::Done(PublishOutcome { answer: PublishAnswer::OriginMoved { found: moved.clone() }, pushed: false })));
        assert_eq!(git.read_ref("refs/heads/main").unwrap(), Some(moved));
        assert_eq!(fs.read(&path).unwrap(), None);
        assert_eq!(git.read_ref(&evidence_ref).unwrap(), origin.read_ref(&evidence_ref).unwrap());
        assert!(git.read_ref(&evidence_ref).unwrap().is_some());
    } else {
        assert_eq!(answer, PublishJudged::Checked(CheckedPublish::OriginUnevidenced { found: moved, names: vec!["ccjin-proven".into()] }));
        assert_eq!(git.read_ref("refs/heads/main").unwrap(), Some(base));
        assert_eq!(fs.read(&path).unwrap(), Some(state.into_bytes()));
        assert_eq!(git.read_ref(&evidence_ref).unwrap(), None);
    }
}

#[test]
fn moved_origin_with_evidence_is_taken_in() { moved_origin_evidence(true); }

#[test]
fn moved_origin_without_evidence_is_refused() { moved_origin_evidence(false); }
