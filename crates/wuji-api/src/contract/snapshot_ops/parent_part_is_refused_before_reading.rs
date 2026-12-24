use crate::contract::SnapshotOwner;
use crate::SnapshotOps;
use std::path::PathBuf;
use wuji_types::{CommitPathsError, CommitPathsFailure, Oid};

pub fn parent_part_is_refused_before_reading<O: SnapshotOwner>(make: impl Fn() -> O) {
    let owner = make();
    let parent = Oid::parse("1111111111111111111111111111111111111111").unwrap();
    let path = PathBuf::from("folder/../file");
    let result = owner.snapshot().commit_paths(&parent, std::slice::from_ref(&path), "snapshot");
    assert!(matches!(result, Err(CommitPathsFailure::Paths(CommitPathsError::ParentPart { path: actual })) if actual == path));
}
