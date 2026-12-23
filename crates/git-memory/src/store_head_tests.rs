// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::{GitFolder, GitObjects, GitRefs, GitRepo};
use wuji_types::RefUpdate;

#[test]
fn head() {
    let (git, _) = TestFiles::repo();
    let dir = git.repo();
    let main = "refs/heads/main";
    assert_eq!(git.head(dir).unwrap(), (Some(main.into()), None));
    let tree = git.tree_of_files(&[]).unwrap();
    let id = git.commit_tree(&tree, &[], "base", None, None).unwrap();
    git.update_refs(&[RefUpdate { refname: main.into(), old: None, new: id.clone() }]).unwrap();
    assert_eq!(git.head(dir).unwrap(), (Some(main.into()), Some(id)));
}
