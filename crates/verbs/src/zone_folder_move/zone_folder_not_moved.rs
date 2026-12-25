use std::path::PathBuf;

use super::{folder_part, FolderRefusal, ZoneFolderOutcome, FOLDER_PARTS};
use crate::report::next_word;

pub fn zone_folder_not_moved(zone: &str, outcome: &ZoneFolderOutcome) -> Option<(String, String)> {
    let (folder, why) = match outcome {
        ZoneFolderOutcome::NoFolder | ZoneFolderOutcome::AtTip { .. } | ZoneFolderOutcome::Moved { .. } => {
            return None;
        }
        ZoneFolderOutcome::Refused { folder, why } => (folder, refusal_why(zone, why)),
        ZoneFolderOutcome::Failed { folder, why } => (folder, why.clone()),
    };
    let part = FOLDER_PARTS[folder_part(outcome)?];
    Some((
        format!("zone folder {} not moved: {why}", folder.display()),
        format!("{part}; then ccwuji folder refresh {} --actor <name>", next_word(&folder.display().to_string())),
    ))
}

fn refusal_why(zone: &str, why: &FolderRefusal) -> String {
    let joined = |paths: &[PathBuf]| paths.iter().map(|path| path.display().to_string()).collect::<Vec<_>>().join(", ");
    match why {
        FolderRefusal::InTheWay(paths) => format!("local changes are in the way at {}", joined(paths)),
        FolderRefusal::Unmerged(paths) => format!("its index has unmerged entries at {}", joined(paths)),
        FolderRefusal::NoZoneCommit => format!("its index matches no commit zone {zone} has held"),
    }
}
