// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::GitRepo;

#[test]
fn common_dir() {
    let (git, _) = TestFiles::repo();
    let top = git.repo();
    for (bare, expected) in [
        (false, top.join(".git")),
        (true, top.to_owned()),
    ] {
        let mut store = git.lock();
        store.bare = bare;
        assert_eq!(store.common_dir(top), expected, "bare={bare}");
    }
}
