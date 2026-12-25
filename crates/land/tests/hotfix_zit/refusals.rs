// codechi:test zit
use git_memory::GitMemory;
use land::publish_hotfix_recorded;
use oplog_memory::LogMemory;
use system_memory::Memory;
use wuji_api::{FileSystem, GitObjects, GitRefs, GitRemote, GitRepo, LogOps};
use wuji_types::{
    CheckedPublish, EvidenceRule, HotfixJudged, HotfixOutcome, HotfixRule, LandRefs, PushLease, PushRef, RefUpdate,
};

fn refusal(case: u8) {
    let git = GitMemory::new("/repo");
    let remote = GitMemory::new("/remote");
    git.add_remote("origin", &remote);
    let log = LogMemory::new(&git);
    let fs = Memory::new();
    let tree = git.tree_of_files(&[]).unwrap();
    let base = git.commit_tree(&tree, &[], "base", None, None).unwrap();
    let parent = git.commit_tree(&tree, &[base.clone()], "hotfix", None, None).unwrap();
    let hotfix = if case == 0 { git.commit_tree(&tree, &[parent.clone()], "other", None, None).unwrap() } else { parent.clone() };
    let main = if case >= 4 { &hotfix } else { &base };
    git.update_refs(&[
        RefUpdate { refname: "refs/heads/main".into(), old: None, new: main.clone() },
        RefUpdate { refname: "refs/heads/integration".into(), old: None, new: base.clone() },
    ]).unwrap();
    git.push_labelled("origin", &[PushRef { refname: "refs/heads/main".into(), new: Some(base.clone()), lease: PushLease::Absent }], None, true).unwrap();
    let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
    let rule = EvidenceRule { land: vec![], publish: vec![] };
    let default_hotfix = HotfixRule { names: vec![] };
    let required = HotfixRule { names: vec!["second".into(), "first".into()] };
    let expected = match case {
        0 => CheckedPublish::Done(HotfixOutcome::NotOnOrigin { parents: vec![parent], origin: base.clone() }),
        1 => CheckedPublish::EvidenceMissing { commit: hotfix.clone(), names: vec!["second".into(), "first".into()] },
        _ => CheckedPublish::NoRule,
    };
    let evidence = if case == 3 || case == 5 { None } else { Some(&rule) };
    let hotfix_rule = if case == 2 || case == 4 { None } else if case == 1 { Some(&required) } else { Some(&default_hotfix) };
    let origin: Option<(&GitMemory, &LogMemory<'_, GitMemory>)> = None;
    assert_eq!(publish_hotfix_recorded(&git, &log, origin, &fs, &refs, "zit@host", true, false, evidence, hotfix_rule, &hotfix).unwrap(), HotfixJudged::Checked(expected));
    assert_eq!(git.read_ref("refs/heads/main").unwrap(), Some(main.clone()));
    assert_eq!(git.read_ref("refs/heads/integration").unwrap(), Some(base.clone()));
    assert_eq!(remote.read_ref("refs/heads/main").unwrap(), Some(base));
    assert_eq!(fs.read(&git.common_dir().unwrap().join("wuji/landing.json")).unwrap(), None);
    let records = log.read_op_log().unwrap().records;
    assert!(records.iter().all(|r| r.kind != "publish-push"));
    if case >= 4 { assert!(records.is_empty()); }
}

macro_rules! cases {
    ($($name:ident: $case:expr),+ $(,)?) => {$ (
        #[test]
        fn $name() { refusal($case); }
    )+};
}
cases!(wrong_parent: 0, missing_names_in_rule_order: 1, missing_hotfix_rule: 2,
    missing_evidence_rule: 3, missing_hotfix_rule_when_main_is_hotfix: 4,
    missing_evidence_rule_when_main_is_hotfix: 5);
