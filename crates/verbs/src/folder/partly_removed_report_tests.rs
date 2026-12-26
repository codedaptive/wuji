// codechi:test zut
use std::path::{Path, PathBuf};

use wuji_types::FolderError;
use crate::report::ExitCode;

use super::partly_removed_report;

#[test]
fn partly_removed_report_words_each_verb_and_path() {
    let rows = [
        (
            "folder", "/wt/a", vec![".git", "build"],
            "/wt/a was partly removed: git removed its worktree entry and left .git, build",
            "whoever holds files in /wt/a open, or may delete them",
            "copy out of /wt/a any file you still need, then delete it by hand (git no longer lists it as a worktree) and run ccwuji sweep",
        ),
        (
            "sweep", "/wt/b", vec![".git"],
            "/wt/b was partly removed: git removed its worktree entry and left .git",
            "whoever holds files in /wt/b open, or may delete them",
            "copy out of /wt/b any file you still need, then delete it by hand (git no longer lists it as a worktree) and run ccwuji sweep",
        ),
        (
            "uninit", "/wt/c", vec![],
            "/wt/c was partly removed: git removed its worktree entry, and what it left there could not be listed",
            "whoever holds files in /wt/c open, or may delete them",
            "copy out of /wt/c any file you still need, then delete it by hand (git no longer lists it as a worktree) and run ccwuji sweep",
        ),
    ];
    for (verb, path, left, first, owner, next) in rows {
        let error = FolderError::PartlyRemoved {
            path: PathBuf::from(path),
            left: left.into_iter().map(PathBuf::from).collect(),
        };
        let report = partly_removed_report(verb, &error, Path::new(path));
        assert_eq!(report.verb, verb, "{verb}");
        assert_eq!(report.exit, ExitCode::Failure, "{verb}");
        assert_eq!(report.outcome, "failed", "{verb}");
        assert_eq!(report.lines, [
            first,
            "its saved work is in its branch, but files git ignores or the snapshot leaves out are in no commit, and some may be left there",
        ], "{verb}");
        assert_eq!(report.owner.as_deref(), Some(owner), "{verb}");
        assert_eq!(report.next, next, "{verb}");
        assert!(report.fields.is_empty(), "{verb}");
    }
}
