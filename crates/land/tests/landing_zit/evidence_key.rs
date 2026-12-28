// codechi:test zit
use git_memory::GitMemory;
use join_memory::JoinMemory;
use land::land_batch_checked_settling;
use oplog_memory::LogMemory;
use std::path::Path;
use system_memory::Memory;
use wuji_api::{FileSystem, GitObjects, GitRefs, GitRepo};
use wuji_types::{BatchLandAnswer, ChangeId, LandRefs, Oid, Receipts, RefUpdate, Squash, UpdateRefsOutcome};

const ID: &str = "klmnopqrstuvwxyzklmnopqrstuvwxyz";

fn commit(git: &GitMemory, parent: Option<&Oid>, text: &str, message: &str) -> Oid {
    let blob = git.write_blob(text.as_bytes()).unwrap();
    let tree = git.tree_of_files(&[("a.txt".into(), blob)]).unwrap();
    git.commit_tree(&tree, &parent.cloned().into_iter().collect::<Vec<_>>(), message, None, None).unwrap()
}

fn land_batch_checked_settling_config(config: &str) {
    let git = GitMemory::new("/evidence");
    let fs = Memory::new();
    let log = LogMemory::new(&git);
    let join = JoinMemory::new(&git);
    let base = commit(&git, None, "base\n", "base\n");
    let tip = commit(&git, Some(&base), "squash\n", &format!("squash\n\nWuji-Change-Id: {ID}\nWuji-Zone: land\n"));
    let updates = ["main", "integration"].map(|name| RefUpdate {
        refname: format!("refs/heads/{name}"), old: None, new: base.clone(),
    });
    assert_eq!(git.update_refs(&updates).unwrap(), UpdateRefsOutcome::Updated);
    let common = git.common_dir().unwrap();
    fs.write_whole(&common.join("wuji/config.json"), config.as_bytes()).unwrap();
    let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
    let squash = Squash { commit: tip.clone(), change_id: ChangeId::parse(ID).unwrap(), source: base.clone(), requests: vec![] };
    let answer = land_batch_checked_settling(&git, &log, &join, &fs, &refs, &squash, "zit@host", &Receipts(&|_: &Path| false)).unwrap();
    assert_eq!(answer.answer, BatchLandAnswer::Landed { integration: tip.clone() });
    let state = format!("{{\"change_id\":\"{ID}\",\"zone\":\"land\",\"squash\":\"{tip}\",\"origin_at_start\":\"{base}\",\"integration\":\"{tip}\"}}\n");
    assert_eq!(fs.read(&common.join("wuji/landing.json")).unwrap(), Some(state.into_bytes()));
    assert!(git.list_refs("refs/wuji/evidence/").unwrap().is_empty());
}

macro_rules! cases {
    ($($name:ident: $config:expr),+ $(,)?) => {$ (
        #[test]
        fn $name() { land_batch_checked_settling_config($config); }
    )+};
}
cases!(
    no_evidence_key: "{}",
    ignored_evidence_key: r#"{"evidence":{"land":["approval"],"publish":["ccjin-proven"]}}"#,
);
