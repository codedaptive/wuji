// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::{GitFolder, GitRepo};

#[test]
fn nested_pins() {
    let (git, _) = TestFiles::repo();
    assert_eq!(git.nested_pins(git.repo()), Ok(vec![]));
    assert!(git.nested_pins(&git.repo().join("unknown")).is_err());
}
