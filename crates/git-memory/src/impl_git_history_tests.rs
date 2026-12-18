// codechi:test zut
use crate::GitMemory;
use wuji_api::{GitHistory, GitObjects};
use wuji_types::Oid;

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
fn patch_id() {
    let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
    let patch = |base, tip| {
        let parent = commit(&git, &[], base);
        git.patch_id(&commit(&git, &[parent], tip)).unwrap().unwrap()
    };
    let original = patch("a\nb\nc", "a\nx\nc");
    for (tip, same) in [("p\nx\nq", true), ("p\ny\nq", false)] {
        assert_eq!(patch("p\nb\nq", tip) == original, same, "{tip:?}");
    }
}
