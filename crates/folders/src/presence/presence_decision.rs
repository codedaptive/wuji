//! presence_decision: the whole presence rule as data, from the root's answer and the record's volume.
//! Covered by presence_decision_tests.

use std::path::Path;

use super::{GoneEvidence, Presence, RootAnswer, WalkAnswer};

/// Present for a folder; Gone only when the root is not found and its nearest answering ancestor is on the
/// record's volume; Unreachable for everything else, with why naming the root, the failing path or both volumes.
pub(crate) fn presence_decision(root: &Path, answer: &RootAnswer, record_volume: Option<u64>) -> Presence {
    let unreachable = |why: String| Presence::Unreachable { why };
    let walk = match answer {
        RootAnswer::Folder => return Presence::Present,
        RootAnswer::NotFolder => return unreachable(format!("{} is not a folder", root.display())),
        RootAnswer::Failed(e) => return unreachable(format!("{} cannot be read: {e}", root.display())),
        RootAnswer::NotFound(walk) => walk,
    };
    let (path, volume) = match walk {
        WalkAnswer::Failed { path, why } => {
            return unreachable(format!("{} is not found and {} cannot be read: {why}", root.display(), path.display()))
        }
        WalkAnswer::NoAncestor => return unreachable(format!("no ancestor of {} answers", root.display())),
        WalkAnswer::Ancestor { path, volume } => (path, *volume),
    };
    let Some(record_volume) = record_volume else {
        // A folder made before volumes were recorded: nothing says which volume its ancestor should be on.
        return unreachable(format!("{} is not found and its record names no volume", root.display()));
    };
    if volume != record_volume {
        return unreachable(format!(
            "{} is not found and its ancestor {} is on volume {volume}, not the record's volume {record_volume}: \
             that volume is not mounted, or came back under another identity",
            root.display(),
            path.display()
        ));
    }
    Presence::Gone {
        evidence: GoneEvidence {
            record_volume,
            ancestor: path.clone(),
            ancestor_volume: volume,
        },
    }
}
