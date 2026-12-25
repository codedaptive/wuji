// codechi:test zut
use crate::test_files::TestFiles;
use std::path::PathBuf;
use wuji_api::{GitFolder, GitObjects, GitRepo};
use wuji_types::NestedPin;

#[test]
fn nested_pins() {
    let (git, _) = TestFiles::repo();
    assert_eq!(git.nested_pins(git.repo()), Ok(vec![]));
    assert!(git.nested_pins(&git.repo().join("unknown")).is_err());

    for case in ["one", "byte order", "replace", "linked folder"] {
        let (git, _) = TestFiles::repo();
        let top = git.repo();
        let linked = top.join("linked");
        let tree = git.tree_of_files(&[]).unwrap();
        let first = git.commit_tree(&tree, &[], "first", None, None).unwrap();
        let second = git.commit_tree(&tree, &[], "second", None, None).unwrap();
        git.worktree_add(&linked, &first, Some("topic")).unwrap();
        let (plants, expected_top, expected_linked) = match case {
            "one" => (
                vec![(top, "nested", &first)],
                vec![NestedPin { path: PathBuf::from("nested"), commit: first.clone() }],
                vec![],
            ),
            "byte order" => (
                vec![(top, "a/b", &first), (top, "a-b", &second)],
                vec![
                    NestedPin { path: PathBuf::from("a-b"), commit: second.clone() },
                    NestedPin { path: PathBuf::from("a/b"), commit: first.clone() },
                ],
                vec![],
            ),
            "replace" => (
                vec![(top, "nested", &first), (top, "nested", &second)],
                vec![NestedPin { path: PathBuf::from("nested"), commit: second.clone() }],
                vec![],
            ),
            "linked folder" => (
                vec![(linked.as_path(), "nested", &first)],
                vec![],
                vec![NestedPin { path: PathBuf::from("nested"), commit: first.clone() }],
            ),
            _ => unreachable!(),
        };
        for (folder, path, commit) in plants {
            git.plant_nested_pin(folder, path, commit).unwrap();
        }
        assert_eq!(git.nested_pins(top).unwrap(), expected_top, "{case}: top");
        assert_eq!(git.nested_pins(&linked).unwrap(), expected_linked, "{case}: linked");
    }
}
