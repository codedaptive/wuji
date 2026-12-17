// codechi:test zut
use crate::GitMemory;
use wuji_api::{GitObjects, GitRefs, GitRemote};
use wuji_types::{OperationLabel, PushLease, PushOutcome, PushRef, RefUpdate, UpdateRefsOutcome};

#[test]
fn labels() {
    let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
    let id = git.commit_tree(&git.tree_of_files(&[]).unwrap(), &[], "root", None, None).unwrap();
    let first = OperationLabel { name: "op".into(), value: "one".into() };
    let second = OperationLabel { name: "op".into(), value: "two".into() };
    assert!(git.labels().is_empty());
    for (branch, label, outcome, expected) in [
        ("one", Some(&first), UpdateRefsOutcome::Updated, vec![first.clone()]),
        ("two", None, UpdateRefsOutcome::Updated, vec![first.clone()]),
        ("two", Some(&second), UpdateRefsOutcome::Stale { refname: "refs/heads/two".into() }, vec![first.clone()]),
        ("three", Some(&second), UpdateRefsOutcome::Updated, vec![first.clone(), second.clone()]),
    ] {
        let update = RefUpdate { refname: format!("refs/heads/{branch}"), old: None, new: id.clone() };
        assert_eq!(git.update_refs_labelled(&[update], label).unwrap(), outcome, "{branch}");
        assert_eq!(git.labels(), expected, "{branch}");
    }
    let remote = GitMemory::new(if cfg!(windows) { r"C:\remote" } else { "/remote" });
    git.add_remote("origin", &remote);
    let push = PushRef { refname: "refs/heads/topic".into(), new: Some(id), lease: PushLease::Absent };
    let third = OperationLabel { name: "WUJI_OP".into(), value: "three".into() };
    assert_eq!(git.push_labelled("origin", &[push], Some(&third), false).unwrap(), [PushOutcome::Pushed]);
    assert_eq!(git.labels(), [first, second, third]);
}
