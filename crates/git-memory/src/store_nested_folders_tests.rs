// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::GitRepo;

#[test]
fn nested_folders() {
    let (git, _) = TestFiles::repo();
    let mut store = git.lock();
    let state = store.folder(git.repo()).unwrap().clone();
    for name in ["one", "one/sub", "onex"] {
        store.folders.insert(git.repo().join(name), state.clone());
    }
    assert_eq!(store.nested_folders(git.repo()), ["one", "one/sub", "onex"]);
    assert_eq!(store.nested_folders(&git.repo().join("one")), ["sub"]);
}
