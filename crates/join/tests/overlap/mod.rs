// codechi:test zit
use super::{author, Fixture, State};
use join::{overlap, OverlapPair};
use std::collections::BTreeMap;
use std::path::PathBuf;
use system_memory::Node;
use wuji_types::{JoinError, Oid, OpenRequest};

#[test]
fn every_same_path_pair_names_the_requests_and_exact_paths_independent_of_input_order() {
    let f = Fixture::new();
    let base = commit(&f, &[("a/b", b"base\n"), ("a-b", b"base\n")], &[], "base\n");
    let alpha = commit(&f, &[("a/b", b"alpha\n"), ("a-b", b"alpha\n"), ("alpha-only", b"one\n")], std::slice::from_ref(&base), "alpha\n");
    let middle = commit(&f, &[("a/b", b"middle\n"), ("a-b", b"middle\n"), ("middle-only", b"two\n")], std::slice::from_ref(&base), "middle\n");
    let zeta = commit(&f, &[("a/b", b"zeta\n"), ("a-b", b"zeta\n"), ("zeta-only", b"three\n")], std::slice::from_ref(&base), "zeta\n");
    f.anchor(&base, &alpha);
    let mut requests = vec![request("zeta", &base, &zeta), request("alpha", &base, &alpha), request("middle", &base, &middle)];
    let expected = vec![
        pair("alpha", "middle", &["a/b", "a-b"]),
        pair("alpha", "zeta", &["a/b", "a-b"]),
        pair("middle", "zeta", &["a/b", "a-b"]),
    ];
    let before = observe(&f);
    assert_eq!(overlap(f.git, &requests).unwrap(), expected);
    requests.reverse();
    assert_eq!(overlap(f.git, &requests).unwrap(), expected);
    assert_eq!(observe(&f), before);
}

#[test]
fn disjoint_requests_use_each_callers_base_and_empty_or_unchanged_requests_add_no_pair() {
    let f = Fixture::new();
    let base_a = commit(&f, &[("left", b"zero\n"), ("right", b"zero\n")], &[], "base a\n");
    let base_b = commit(&f, &[("left", b"upstream\n"), ("right", b"zero\n")], std::slice::from_ref(&base_a), "base b\n");
    let left = commit(&f, &[("left", b"request\n"), ("right", b"zero\n")], std::slice::from_ref(&base_a), "left\n");
    let right = commit(&f, &[("left", b"upstream\n"), ("right", b"request\n")], std::slice::from_ref(&base_b), "right\n");
    f.anchor(&base_b, &left);
    let before = observe(&f);
    assert!(overlap(f.git, &[]).unwrap().is_empty());
    assert!(overlap(f.git, &[request("left", &base_a, &left)]).unwrap().is_empty());
    assert!(overlap(f.git, &[
        request("left", &base_a, &left), request("right", &base_b, &right),
        request("unchanged", &base_b, &base_b),
    ]).unwrap().is_empty());
    assert_eq!(observe(&f), before);
}

#[test]
fn supplied_snapshot_commit_finds_unsaved_overlap_while_request_branch_tip_does_not() {
    let f = Fixture::new();
    let base = commit(&f, &[("shared", b"base\n")], &[], "base\n");
    let other = commit(&f, &[("shared", b"other request\n")], std::slice::from_ref(&base), "other\n");
    f.anchor(&base, &base);
    let snapshot = commit(&f, &[("shared", b"unsaved snapshot bytes\n")], std::slice::from_ref(&base), "caller snapshot\n");
    assert_eq!(f.blob(&snapshot, "shared"), b"unsaved snapshot bytes\n");
    assert_eq!(f.git_ref("refs/heads/topic"), Some(base.clone()));
    let before = observe(&f);
    assert!(overlap(f.git, &[request("unsaved", &base, &base), request("other", &base, &other)]).unwrap().is_empty());
    assert_eq!(overlap(f.git, &[
        request("unsaved", &base, &snapshot), request("other", &base, &other),
    ]).unwrap(), vec![pair("other", "unsaved", &["shared"])]);
    assert_eq!(observe(&f), before);
}

#[test]
fn a_rename_overlaps_both_its_old_and_new_path_including_spaces_and_newlines() {
    let f = Fixture::new();
    let old = "old\nname";
    let new = "new name";
    let base = commit(&f, &[(old, b"rename payload\n")], &[], "base\n");
    let renamed = commit(&f, &[(new, b"rename payload\n")], std::slice::from_ref(&base), "rename\n");
    let edit_old = commit(&f, &[(old, b"edited original\n")], std::slice::from_ref(&base), "old user\n");
    let add_new = commit(&f, &[(old, b"rename payload\n"), (new, b"added independently\n")], std::slice::from_ref(&base), "new user\n");
    f.anchor(&base, &renamed);
    let before = observe(&f);
    assert_eq!(overlap(f.git, &[
        request("rename", &base, &renamed), request("old-user", &base, &edit_old), request("new-user", &base, &add_new),
    ]).unwrap(), vec![pair("new-user", "rename", &[new]), pair("old-user", "rename", &[old])]);
    assert_eq!(observe(&f), before);
}

#[test]
fn overlap_and_repeat_preserve_all_refs_dirty_index_work_files_and_repository_files() {
    let f = Fixture::new();
    let base = commit(&f, &[("shared", b"base\n")], &[], "base\n");
    let left = commit(&f, &[("shared", b"left\n")], std::slice::from_ref(&base), "left\n");
    let right = commit(&f, &[("shared", b"right\n")], std::slice::from_ref(&base), "right\n");
    f.anchor(&base, &left);
    f.set_index(&f.tree(&[("shared", b"staged bytes\n")]));
    f.write("shared", b"unstaged bytes\n");
    f.write("untracked/local\nfile", b"untracked bytes\0\xff");
    assert_eq!(f.blob(&f.index_tree(), "shared"), b"staged bytes\n");
    let before = observe(&f);
    let requests = [request("left", &base, &left), request("right", &base, &right)];
    for _ in 0..2 {
        assert_eq!(overlap(f.git, &requests).unwrap(), vec![pair("left", "right", &["shared"])]);
        assert_eq!(observe(&f), before);
    }
    assert_eq!(f.read("shared").unwrap(), b"unstaged bytes\n");
}

#[test]
fn missing_base_and_missing_tip_are_typed_git_refusals_not_partial_overlap_answers() {
    let f = Fixture::new();
    let base = commit(&f, &[("shared", b"base\n")], &[], "base\n");
    let left = commit(&f, &[("shared", b"left\n")], std::slice::from_ref(&base), "left\n");
    let right = commit(&f, &[("shared", b"right\n")], std::slice::from_ref(&base), "right\n");
    f.anchor(&base, &left);
    let missing = Oid::parse("0000000000000000000000000000000000000000").unwrap();
    let before = observe(&f);
    for (bad_base, bad_tip) in [(&missing, &right), (&base, &missing)] {
        let error = overlap(f.git, &[
            request("left", &base, &left), request("right", &base, &right), request("bad", bad_base, bad_tip),
        ]).unwrap_err();
        let JoinError::Git(git_error) = &error else { panic!("expected typed Git refusal: {error:?}") };
        assert!(git_error.stderr.contains(missing.as_str()), "{error:?}");
        assert_eq!(observe(&f), before);
    }
}

fn request(name: &str, base: &Oid, tip: &Oid) -> OpenRequest {
    OpenRequest { name: name.into(), base: base.clone(), tip: tip.clone() }
}

fn pair(first: &str, second: &str, paths: &[&str]) -> OverlapPair {
    OverlapPair { first: first.into(), second: second.into(), paths: paths.iter().map(PathBuf::from).collect() }
}

fn commit(f: &Fixture, files: &[(&str, &[u8])], parents: &[Oid], message: &str) -> Oid {
    f.commit(&f.tree(files), parents, message, &author("Overlap fixture", "1700000000 +0000"))
}

#[derive(Debug, PartialEq, Eq)]
struct Observed {
    refs_index_head: State,
    files: BTreeMap<PathBuf, Node>,
}

fn observe(f: &Fixture) -> Observed {
    Observed { refs_index_head: f.state(), files: f.files.tree() }
}
