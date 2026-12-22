use super::RemoveStep;
use crate::record::FolderKind;

pub(crate) fn kind_head_step(kind: FolderKind, expected: &str, head_branch: &str) -> Option<RemoveStep> {
    if kind == FolderKind::Zone {
        Some(RemoveStep::ZoneFolder)
    } else if head_branch != expected {
        Some(RemoveStep::OffBranch)
    } else {
        None
    }
}
