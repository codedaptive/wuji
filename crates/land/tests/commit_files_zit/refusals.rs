// codechi:test zit
use crate::fixture::{refs, Fixture, ACTOR, RECEIPT};
use land::{commit_files_with_commit_hooks, CommitFilesError, HookedCommitFilesCommitError};
use oplog_memory::LogMemory;
use snapshot_memory::SnapshotMemory;
use std::path::{Path, PathBuf};
use wuji_api::{GitFolder, LogOps};
use wuji_types::{CommitPathsError, CommitPathsFailure};

#[test]
fn commit_files_refusals_leave_landing_unchanged() {
    for case in ["no landing", "folder off tip", "absolute path"] {
        let fx = Fixture::new();
        let log = LogMemory::new(&fx.git);
        let snapshot = SnapshotMemory::new();
        if case != "no landing" {
            fx.landed();
        }
        if case == "folder off tip" {
            fx.git.put_on_branch(Path::new("/repo"), "refs/heads/main", None).unwrap();
        }
        if case == "absolute path" {
            snapshot.answer_commit_paths(Err(CommitPathsFailure::Paths(CommitPathsError::Absolute { path: PathBuf::from("/outside") })));
        }
        let before = fx.state();
        let path = if case == "absolute path" { "/outside" } else { RECEIPT };
        let answer = commit_files_with_commit_hooks(&fx.git, &log, &snapshot, &fx.fs, &refs(), &[PathBuf::from(path)], "receipt\n", ACTOR);
        match case {
            "no landing" => assert!(matches!(answer, Err(HookedCommitFilesCommitError::CommitFiles(CommitFilesError::NotLanding)))),
            "folder off tip" => assert!(matches!(answer, Err(HookedCommitFilesCommitError::CommitFiles(CommitFilesError::FolderOffTip { folder: Some(folder), integration })) if folder == fx.base && integration == fx.squash)),
            _ => assert!(matches!(answer, Err(HookedCommitFilesCommitError::CommitFiles(CommitFilesError::Paths(CommitPathsError::Absolute { path }))) if path == Path::new("/outside"))),
        }
        assert_eq!(fx.branch("integration"), fx.squash, "{case}");
        assert_eq!(fx.state(), before, "{case}");
        assert!(log.read_op_log().unwrap().records.is_empty(), "{case}");
    }
}
