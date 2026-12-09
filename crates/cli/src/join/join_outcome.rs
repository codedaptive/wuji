//! What one `ccwuji join` did, as join_report reads it.
//! A bare type; join_report_tests exercises it.

use ::join::{AsZone, BaseJoinAnswer};
use snapshot::SaveOutcome;

use crate::zone_folder_move::FollowedFolder;

use super::PendingMove;

/// `request_ref` is the full ref name; `finished_move` the pending folder move (the last rebase's, a joined partner
/// request's, an undo's, an absorb's or a folder keep's), which this join finished or found already done (None when none was pending);
/// `snapshot_written` whether the finished move's snapshot or the formatter's snapshot before the save wrote a commit
/// and moved the snapshot ref; `save` the save of the folder's work before the join (its `written`: whether it moved
/// the request branch); `answer` join_on_base_with_settling's join on the request's recorded base; `as_zone` each
/// request partner the join read as its zone's tip, in the order named (empty for a plain join); `zone` the request's
/// zone; `zone_folder` what
/// became of the zone folder on refs/heads/zone/<zone> when the join moved that branch, follow_zone_folder's answer:
/// brought or left on its partner merge, or Err when git could not list the worktrees (None when the join did not
/// move the branch, or no live folder is on it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JoinOutcome {
    pub request_ref: String,
    pub snapshot_written: bool,
    pub finished_move: Option<PendingMove>,
    pub save: SaveOutcome,
    pub answer: BaseJoinAnswer,
    pub as_zone: Vec<AsZone>,
    pub zone: String,
    pub zone_folder: Option<Result<FollowedFolder, String>>,
}
