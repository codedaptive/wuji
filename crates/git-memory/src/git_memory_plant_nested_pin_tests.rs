// codechi:test zut
use crate::test_files::TestFiles;
use std::path::PathBuf;
use wuji_api::{GitFolder, GitObjects, GitRepo};
use wuji_types::NestedPin;

#[test]
fn plant_nested_pin() {
    let (git, files) = TestFiles::repo();
    let root = git.repo();
    let tree = git.tree_of_files(&[]).unwrap();
    let commit = git.commit_tree(&tree, &[], "base", None, None).unwrap();
    assert!(git.plant_nested_pin(&root.join("missing"), "nested", &commit).is_err());

    let linked = root.join("linked");
    git.worktree_add(&linked, &commit, Some("topic")).unwrap();
    files.make_link(root, &root.join("door"));
    git.plant_nested_pin(&root.join("door/linked"), "nested", &commit).unwrap();
    assert_eq!(git.nested_pins(&linked).unwrap(), vec![NestedPin {
        path: PathBuf::from("nested"),
        commit,
    }]);
}
