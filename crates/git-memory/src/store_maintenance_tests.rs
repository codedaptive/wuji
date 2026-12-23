// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::GitFolder;

#[test]
fn maintenance() {
    let (git, _) = TestFiles::repo();
    assert_eq!(git.maintenance(), Ok(()));
}
