//! choice_refusal: the refusal of an undo by what choose_undo found, given whether the folder's zone is paused.

use std::path::Path;

use super::{undo_refusal, UndoChoice};
use crate::report::Report;
use crate::zone_pause::zone_paused_refusal;

/// ZoneOwns while `zone` is paused in `paused_folder`: zone_paused_refusal (SPEC-cli 06: undo of a zone op refuses
/// while the zone is paused), next `ccwuji resolve in <folder>`, since backing the join out cannot start until the
/// zone's replay is resolved. Every other case, and ZoneOwns of an unpaused zone, is undo_refusal's answer.
/// choose_undo gives ZoneOwns only for an op that moved refs/heads/zone/<zone> of this folder's own zone, so `zone`
/// is that zone.
pub fn choice_refusal(choice: &UndoChoice, zone: &str, paused_folder: Option<&Path>) -> Option<Report> {
    match (choice, paused_folder) {
        (UndoChoice::ZoneOwns { .. }, Some(folder)) => Some(zone_paused_refusal(
            "undo",
            zone,
            folder,
            "nothing was undone",
            &format!("ccwuji resolve in {}", folder.display()),
        )),
        _ => undo_refusal(choice),
    }
}
