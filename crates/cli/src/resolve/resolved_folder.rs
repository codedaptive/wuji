//! ResolvedFolder: what became of a zone folder that bring_resolved_folder brought after a resolve in it moved the
//! zone (SPEC-cli 03, "In a zone folder"), with where its index stands when the move failed.
//! A bare type; zone_resolve_report_tests exercises each variant.

use std::path::PathBuf;

use super::IndexAt;
use crate::zone_folder_move::ZoneFolderOutcome;

/// Ended: the folder was already at the new tip (AtTip), was brought there (Moved), or nothing in it moved
/// (Refused); bring_resolved_folder gives no other ZoneFolderOutcome here. Failed: git failed on it; `why` says what,
/// in the cli's words, and `index_at` where its index stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolvedFolder {
    Ended(ZoneFolderOutcome),
    Failed { folder: PathBuf, why: String, index_at: IndexAt },
}
