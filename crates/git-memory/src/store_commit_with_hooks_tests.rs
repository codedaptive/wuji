// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::{GitFolder, GitObjects};
use wuji_types::HookedCommitOutcome;

#[test]
fn commit_with_hooks() {
    let (git, _) = TestFiles::repo();
    let tree = git.tree_of_files(&[]).unwrap();
    for message in ["base", "title\n\nbody\n"] {
        let commit = git.commit_tree(&tree, &[], message, None, None).unwrap();
        assert_eq!(git.commit_with_hooks(&tree, &[], message, None, None).unwrap(),
            HookedCommitOutcome::Committed { commit, message: message.into() });
    }
}
