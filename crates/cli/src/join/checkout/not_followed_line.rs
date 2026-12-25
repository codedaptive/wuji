use std::path::PathBuf;

use verbs::zone_folder_move::{FolderRefusal, ZoneFolderOutcome};

pub(crate) fn not_followed_line(parent: &str, outcome: &ZoneFolderOutcome) -> Option<String> {
    let (folder, why) = match outcome {
        ZoneFolderOutcome::NoFolder | ZoneFolderOutcome::AtTip { .. } | ZoneFolderOutcome::Moved { .. } => return None,
        ZoneFolderOutcome::Failed { folder, why } => (folder, why.clone()),
        ZoneFolderOutcome::Refused { folder, why } => {
            let why = match why {
                FolderRefusal::InTheWay(paths) => format!("local changes are in the way at {}", joined(paths)),
                FolderRefusal::Unmerged(paths) => format!("its index has unmerged entries at {}", joined(paths)),
                FolderRefusal::NoZoneCommit => format!("its index is not at the tip {parent} moved from"),
            };
            (folder, why)
        }
    };
    Some(format!("checkout {} not moved: {why}", folder.display()))
}

fn joined(paths: &[PathBuf]) -> String {
    paths.iter().map(|path| path.display().to_string()).collect::<Vec<_>>().join(", ")
}
