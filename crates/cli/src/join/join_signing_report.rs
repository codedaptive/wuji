//! join_signing_report: commit_signing_report for a JoinRunError, for the verbs whose join, replay or absorb writes
//! commits (join, resolve, absorb, folder release).

use wuji_types::{JoinError, JoinRunError};

use crate::report::{commit_signing_report, Report};

/// commit_signing_report under `verb`, with `moved`, for the GitError of a Git or a Replay's Git: a replay's
/// commit_tree, which signs, gives JoinRunError::Replay(JoinError::Git). None for every other error and for a GitError
/// that is not a signing failure.
pub(crate) fn join_signing_report(verb: &str, error: &JoinRunError, moved: Option<&str>) -> Option<Report> {
    match error {
        JoinRunError::Git(git) | JoinRunError::Replay(JoinError::Git(git)) => commit_signing_report(verb, git, moved),
        _ => None,
    }
}
