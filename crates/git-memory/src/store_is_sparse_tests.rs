// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::{GitFolder, GitRepo};

#[test]
fn is_sparse() {
    let (git, _) = TestFiles::repo();
    assert!(!git.is_sparse(git.repo()).unwrap());
    git.sparse_set(git.repo(), &[]).unwrap();
    assert!(!git.is_sparse(git.repo()).unwrap());

    for (indexed, expected) in [(false, false), (true, true)] {
        let (git, _, dir, _) = TestFiles::sparse_worktree();
        if indexed {
            git.sparse_set(&dir, &["src2".into()]).unwrap();
        }
        git.zero_head(&dir).unwrap();
        if !indexed {
            git.sparse_set(&dir, &["src2".into()]).unwrap_err();
            assert_eq!(git.is_sparse(&dir), Ok(false));
            assert_eq!(git.sparse_list(&dir).unwrap(), [std::path::PathBuf::from("src2")]);
        }
        assert_eq!(git.sparse_add(&dir, &["src".into(), "src2".into()]), Ok(()));
        assert_eq!(git.is_sparse(&dir), Ok(expected), "indexed: {indexed}");
    }
}
