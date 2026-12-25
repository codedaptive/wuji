//! What one `ccwuji join` did, as join_report reads it.
//! A bare type; join_report_tests exercises it.

use wuji_types::{AsZone, BaseJoinAnswer, SaveOutcome};

use verbs::zone_folder_move::FollowedFolder;

use super::PendingMove;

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
