use super::{FolderRefusal, ZoneFolderOutcome};

pub fn folder_part(outcome: &ZoneFolderOutcome) -> Option<usize> {
    match outcome {
        ZoneFolderOutcome::NoFolder | ZoneFolderOutcome::AtTip { .. } | ZoneFolderOutcome::Moved { .. } => None,
        ZoneFolderOutcome::Refused { why: FolderRefusal::InTheWay(_), .. } => Some(0),
        ZoneFolderOutcome::Refused { why: FolderRefusal::Unmerged(_), .. } => Some(1),
        ZoneFolderOutcome::Refused { why: FolderRefusal::NoZoneCommit, .. } => Some(2),
        ZoneFolderOutcome::Failed { .. } => Some(3),
    }
}
