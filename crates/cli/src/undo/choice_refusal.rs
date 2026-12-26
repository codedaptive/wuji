use std::path::Path;

use super::{undo_refusal, UndoChoice};
use verbs::report::{Holder, Report};
use verbs::zone_pause::{resolve_in_next, zone_paused_refusal};

pub fn choice_refusal(
    choice: &UndoChoice,
    zone: &str,
    paused_folder: Option<&Path>,
    holder: Holder,
) -> Option<Report> {
    match (choice, paused_folder) {
        (UndoChoice::ZoneOwns { .. }, Some(folder)) => {
            Some(zone_paused_refusal("undo", zone, folder, "nothing was undone", &resolve_in_next(folder)))
        }
        _ => undo_refusal(choice, holder),
    }
}
