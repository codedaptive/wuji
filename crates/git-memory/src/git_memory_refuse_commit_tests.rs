// codechi:test zut
use crate::GitMemory;
use wuji_api::{GitFolder, GitObjects};
use wuji_types::{HookedCommitOutcome, HookedCommitRefusal};

#[test]
fn refuse_commit() {
    let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
    let separate = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
    let tree = git.tree_of_files(&[]).unwrap();
    let separate_tree = separate.tree_of_files(&[]).unwrap();
    let commit = separate.commit_tree(&separate_tree, &[], "subject\n", None, None).unwrap();
    git.refuse_commit(HookedCommitRefusal { hook: "pre-commit", code: 3, output: "no\n".into() });
    for call in ["first", "second"] {
        assert_eq!(
            git.commit_with_hooks(&tree, &[], "subject\n", None, None),
            Ok(HookedCommitOutcome::Refused(HookedCommitRefusal {
                hook: "pre-commit", code: 3, output: "no\n".into(),
            })),
            "{call}",
        );
        assert!(git.object_bytes(std::slice::from_ref(&commit)).is_err(), "{call}");
    }
}
