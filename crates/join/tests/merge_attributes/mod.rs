// codechi:test rit
//! Joins from a linked folder with merge attributes in the common repository's info/attributes.

use super::{Fixture, ACTOR, REQUEST_REF, ZONE, ZONE_REF};
use gitio::{Git, Oid};
use join::JoinAnswer;
use std::{fs, path::PathBuf};

fn setup(union: bool) -> (Fixture, PathBuf, Oid, Oid) {
    let mut f = Fixture::new();
    let base = f.commit(&[("CHANGELOG.md", b"base\n")], None, "base\n");
    let request = f.commit(&[("CHANGELOG.md", b"base\nrequest\n")], Some(&base), "request\n");
    let zone = f.commit(&[("CHANGELOG.md", b"base\nzone\n")], Some(&base), "zone\n");
    f.run(&["update-ref", ZONE_REF, zone.as_str()], None, false);
    f.run(&["update-ref", REQUEST_REF, request.as_str()], None, false);
    let linked = f.repo.path.join("linked");
    f.run(&["worktree", "add", linked.to_str().unwrap(), "request/zit"], None, false);
    if union {
        let info = f.repo.path.join(".git/info");
        fs::create_dir_all(&info).unwrap();
        fs::write(info.join("attributes"), b"CHANGELOG.md merge=union\n").unwrap();
    }
    f.git = Git::new(&linked);
    (f, linked, request, zone)
}

#[test]
fn linked_join_reads_union_from_common_info_attributes() {
    let (f, linked, request, zone) = setup(true);
    let answer = f.caller(|| join::join(&f.git, &linked, ZONE, REQUEST_REF, ACTOR));
    assert!(matches!(&answer, JoinAnswer::Rebased { from, folder_tree: None, .. } if *from == request), "expected Rebased from request, got {answer:?}");
    let JoinAnswer::Rebased { to, .. } = answer else { unreachable!() };
    assert_eq!(f.run(&["show", &format!("{to}:CHANGELOG.md")], None, false).as_bytes(), b"base\nzone\nrequest\n");
    assert_eq!(f.git.commit_info(&to).unwrap().parents, vec![zone]);
}

#[test]
fn linked_join_without_union_conflicts_in_linked_git_dir() {
    let (f, linked, request, _) = setup(false);
    let answer = f.caller(|| join::join(&f.git, &linked, ZONE, REQUEST_REF, ACTOR));
    let JoinAnswer::Conflicted { commit, files, state } = answer else {
        panic!("expected Conflicted, got {answer:?}");
    };
    assert_eq!(commit, request);
    assert_eq!(files, vec![PathBuf::from("CHANGELOG.md")]);
    assert!(state.ends_with("worktrees/linked/wuji-join.json"), "{state:?}");
}
