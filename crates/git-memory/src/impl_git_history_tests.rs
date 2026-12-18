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
fn range_diff_ranges() {
    let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
    let root = commit(&git, &[], "root");
    let left = commit(&git, std::slice::from_ref(&root), "left");
    let right = commit(&git, std::slice::from_ref(&root), "right");
    assert!(git.range_diff_ranges(&root, &left, &root, &right).is_err());
}
