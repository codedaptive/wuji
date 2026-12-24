use crate::contract::{commit, SnapshotOwner};
use crate::{GitFolder, GitHistory, GitObjects, GitRefs, GitRepo, SnapshotOps};
use wuji_types::CommitPathsOutcome;

pub fn no_paths_are_the_same<O: SnapshotOwner, G: GitRefs + GitObjects + GitHistory + GitRepo + GitFolder>(
    make: impl Fn() -> O, git: impl Fn(&O) -> &G,
) {
    let owner = make();
    let parent = commit(git(&owner), &[], &[], "parent\n");
    assert!(matches!(owner.snapshot().commit_paths(&parent, &[], "snapshot"), Ok(CommitPathsOutcome::Same)));
}
