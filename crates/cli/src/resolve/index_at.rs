//! IndexAt: where a zone folder's index stands after bring_resolved_folder failed on it (SPEC-cli 03, "In a zone
//! folder", Failed).
//! A bare type: it holds no behaviour, so it has no sibling test. failed_folder_answer_tests exercises each variant
//! (OldTip, FolderTree and AsFirstRunLeft each name their index line there).

/// OldTip: the folder move failed and the index was set back to the zone's old tip. FolderTree: setting it back
/// failed, so the index is at the resolved tree. AsFirstRunLeft: git failed before the index was set to the
/// resolved tree, or as it set it, so the index is as the first run left it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexAt {
    OldTip,
    FolderTree,
    AsFirstRunLeft,
}
