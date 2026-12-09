//! AfterPublishFolder: what after-publish did with one named zone's folder.
//! A bare type; after_publish_report_tests exercises both variants.

use std::path::PathBuf;

use crate::zone_folder_move::ZoneFolderOutcome;

/// Brought: the folder as bring_zone_folder answered, or NoFolder, which run_after_publish's zone_folder gives for a
/// zone with no folder or a folder that is gone. OnMerge: the zone folder at this path stands on a partner merge
/// (its record's `merge`), so it was left where it is; its plain refresh brings it to the tip (SPEC-cli 06).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AfterPublishFolder {
    Brought(ZoneFolderOutcome),
    OnMerge(PathBuf),
}
