//! Every way a re-review can fail.
//! A bare type; rereview_error_source_tests exercises each variant, and same_change_tests and
//! plan_rereview_tests the refusals; rereview_error_display_tests the Git, Trailers, NotSameChange and NoParent
//! texts.

use gitio::{GitError, Oid};
use oplog::{ChangeId, WujiTrailerError};

/// A re-review that git could not answer, or that Wuji refuses.
#[derive(Debug)]
pub enum RereviewError {
    /// git could not read a commit, produce the range-diff or a patch ID.
    Git(GitError),
    /// A commit's Wuji trailers could not be read.
    Trailers(WujiTrailerError),
    /// The two commits do not carry one Wuji-Change-Id; None is a commit with no Wuji-Change-Id.
    NotSameChange { reviewed: Oid, reviewed_id: Option<ChangeId>, new: Oid, new_id: Option<ChangeId> },
    /// The commit is a root, so it has no parent to diff from.
    NoParent { commit: Oid },
}
