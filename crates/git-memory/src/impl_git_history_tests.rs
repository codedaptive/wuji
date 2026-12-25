// codechi:test zut
use crate::GitMemory;
use std::path::PathBuf;
use wuji_api::{GitHistory, GitObjects};
use wuji_types::{Oid, TreeEntryKind::{self, *}};

fn commit(git: &GitMemory, parents: &[Oid], text: &str) -> Oid {
    let blob = git.write_blob(text.as_bytes()).unwrap();
    let tree = git.tree_of_files(&[("file".into(), blob)]).unwrap();
    git.commit_tree(&tree, parents, text, None, None).unwrap()
}

#[test]
fn is_ancestor() {
    let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
    let root = commit(&git, &[], "root");
    let tip = commit(&git, std::slice::from_ref(&root), "tip");
    let unknown = Oid::parse(&"a".repeat(40)).unwrap();
    for (case, a, b, expected) in [
        ("ancestor", &root, &tip, Some(true)),
        ("same", &tip, &tip, Some(true)),
        ("descendant", &tip, &root, Some(false)),
        ("unknown", &unknown, &tip, None),
    ] {
        assert_eq!(git.is_ancestor(a, b).ok(), expected, "{case}");
    }
}

#[test]
fn first_parent_list() {
    let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
    let root = commit(&git, &[], "root");
    let one = commit(&git, std::slice::from_ref(&root), "one");
    let two = commit(&git, std::slice::from_ref(&one), "two");
    let side = commit(&git, std::slice::from_ref(&root), "side");
    let merge = commit(&git, &[two.clone(), side], "merge");
    for (case, tip, expected) in [
        ("oldest first", &two, vec![one.clone(), two.clone()]),
        ("first parent only", &merge, vec![one, two.clone(), merge.clone()]),
        ("same", &root, vec![]),
    ] {
        assert_eq!(git.first_parent_list(&root, tip).unwrap(), expected, "{case}");
    }
}

#[test]
fn changed_files() {
    let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
    let blob = git.write_blob(b"x\n").unwrap();
    let tree = |kind: TreeEntryKind| git.tree_of_entries(&[("file".into(), kind, blob.clone())]).unwrap();
    for (case, old, new, expected) in [
        ("made executable", File, ExecutableFile, vec![PathBuf::from("file")]),
        ("made a link", File, Link, vec!["file".into()]),
        ("same kind and blob", ExecutableFile, ExecutableFile, vec![]),
    ] {
        assert_eq!(git.changed_files(&tree(old), &tree(new)).unwrap(), expected, "{case}");
    }
}

#[test]
fn patch_id() {
    let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
    let patch = |base, tip| {
        let parent = commit(&git, &[], base);
        git.patch_id(&commit(&git, &[parent], tip)).unwrap().unwrap()
    };
    let original = patch("a\nb\nc", "a\nx\nc");
    let long = patch("0\n1\n2\na\nb\nc", "0\n1\n2\na\nx\nc");
    for (case, reference, base, tip, same) in [
        ("outside context", &long, "p\nq\n1\n2\na\nb\nc", "p\nq\n1\n2\na\nx\nc", true),
        ("third context line", &long, "0\np\n2\na\nb\nc", "0\np\n2\na\nx\nc", false),
        ("nearby context", &original, "p\nb\nq", "p\nx\nq", false),
        ("different edit", &original, "a\nb\nc", "a\ny\nc", false),
        ("whitespace", &original, "a\n b\nc", "a\nx\t\nc", true),
    ] {
        assert_eq!(&patch(base, tip) == reference, same, "{case}");
    }
}

#[test]
fn patch_id_mode_only() {
    let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
    let blob = git.write_blob(b"x\n").unwrap();
    let commit = |parents: &[Oid], kind: TreeEntryKind| {
        let tree = git.tree_of_entries(&[("file".into(), kind, blob.clone())]).unwrap();
        git.commit_tree(&tree, parents, "mode", None, None).unwrap()
    };
    let patch = |old, new| git.patch_id(&commit(&[commit(&[], old)], new)).unwrap();
    let made_executable = patch(File, ExecutableFile);
    assert!(made_executable.is_some());
    assert_ne!(made_executable, patch(ExecutableFile, File));
}

#[test]
fn patch_id_pinned() {
    let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
    let rows = [
        ("swap", "x\ny\n", "y\nx\n", "2321762bdf7996fab6e4d284a06eb7e6fc374e2a"),
        ("aba to bab", "a\nb\na\n", "b\na\nb\n", "f5624e91ef228a71b83157f799c1f2964d189f51"),
        (
            "delete and insert in one hunk",
            "a\nb\nc\nd\n",
            "a\nX\nY\nZ\nd\n",
            "5a8e1090e4b0cfddb335474f2daa4e24d7339608",
        ),
        (
            "myers paper",
            "a\nb\nc\na\nb\nb\na\n",
            "c\nb\na\nb\na\nc\n",
            "97270120ff0ad278e2dbae8a48e06a9952037f67",
        ),
        (
            "two hunks",
            "a\n1\n2\n3\n4\n5\n6\n7\nb",
            "x\n1\n2\n3\n4\n5\n6\n7\ny",
            "0b0f98092fcf57f31b710e5ed4875c15034d53e5",
        ),
        ("new file", "", "a\nb\n", "34f7abf2357c260bad672c389e0eef0acfdd90d8"),
        (
            "repeated lines",
            "a\na\nb\na\n",
            "a\nb\na\na\n",
            "217636585a479138bfd54598eb22d42c9a37c387",
        ),
    ];
    let actual: Vec<(&str, String)> = rows
        .iter()
        .map(|&(case, base, tip, _)| {
            let parent = commit(&git, &[], base);
            let child = commit(&git, std::slice::from_ref(&parent), tip);
            (case, git.patch_id(&child).unwrap().unwrap().as_str().to_string())
        })
        .collect();
    let expected: Vec<(&str, String)> = rows.iter().map(|&(case, _, _, id)| (case, id.to_string())).collect();
    assert_eq!(actual, expected);
}

#[test]
fn range_diff_ranges() {
    let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
    let root = commit(&git, &[], "root");
    let left = commit(&git, std::slice::from_ref(&root), "left");
    let right = commit(&git, std::slice::from_ref(&root), "right");
    assert!(git.range_diff_ranges(&root, &left, &root, &right).is_err());
}
