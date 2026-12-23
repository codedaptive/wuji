use wuji_types::Oid;

use super::{kind_head_step, RemoveStep};
use crate::record::FolderKind;

pub(crate) fn remove_step_for(
    kind: FolderKind,
    expected: &str,
    head_branch: &str,
    tip: &Oid,
    merge_base: Option<&Oid>,
) -> RemoveStep {
    if let Some(step) = kind_head_step(kind, expected, head_branch) {
        return step;
    }
    if merge_base == Some(tip) {
        return RemoveStep::Go;
    }
    RemoveStep::NotJoined
}
