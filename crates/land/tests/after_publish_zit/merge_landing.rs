// codechi:test zit
use crate::fixture::{commit, refs, set_ref, zone, ACTOR};
use git_memory::GitMemory;
use join_memory::JoinMemory;
use land::{after_publish_settling, ZoneMove};
use oplog_memory::LogMemory;
use std::path::Path;
use wuji_api::GitRefs;
use wuji_types::Receipts;

#[test]
fn after_publish_settling_finds_squash_on_merge_second_parent() {
    let git = GitMemory::new("/repo");
    let base = commit(&git, &[], "base\n");
    let tip = commit(&git, std::slice::from_ref(&base), "zone work\n");
    let squash = commit(&git, std::slice::from_ref(&base),
        &format!("squash\n\nWuji-Zone: land\nWuji-Squash-Of: {tip}\n"));
    let earlier = commit(&git, std::slice::from_ref(&base), "other publish\n");
    let origin = commit(&git, &[earlier, squash], "merge\n");
    set_ref(&git, "refs/heads/main", &origin);
    set_ref(&git, "refs/heads/zone/land", &tip);
    let log = LogMemory::new(&git);
    let join = JoinMemory::new(&git);
    let moves = after_publish_settling(&git, &log, &join, &refs(), &zone("land"), &[], ACTOR,
        &Receipts(&|_: &Path| false)).unwrap();
    assert_eq!(moves[0].answer, ZoneMove::Moved { zone: "land".into(), old: tip,
        new: origin.clone(), rebase: vec![] });
    assert_eq!(git.read_ref("refs/heads/zone/land").unwrap(), Some(origin.clone()));
    assert_eq!(git.read_ref("refs/heads/main").unwrap(), Some(origin));
}
