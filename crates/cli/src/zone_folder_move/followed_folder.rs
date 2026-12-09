//! FollowedFolder: what became of a zone folder a zone-moving verb (after-publish, join, restore) followed to its
//! zone branch's tip. A bare type; after_publish_report_tests and followed_folder_note_tests exercise both variants.

use std::path::PathBuf;

use super::ZoneFolderOutcome;

/// Brought: the folder as bring_zone_folder answered, or NoFolder, which bring_or_leave gives for a folder that is
/// gone and run_after_publish's zone_folder gives for a zone with no folder. OnMerge: the zone folder at this path
/// stands on a partner merge (its record's `merge`), so it was left where it is; its plain refresh brings it to the
/// tip (SPEC-cli 06).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FollowedFolder {
    Brought(ZoneFolderOutcome),
    OnMerge(PathBuf),
}
