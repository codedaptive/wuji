use verbs::report::OutValue;

use crate::join::{finished_move_part, PendingMove};
use crate::save::{checkout_finished_move_line, checkout_save_report, save_report, SavedLocal};

const SAVE_FIELDS: [&str; 6] = ["finished_move_from", "finished_move_to", "written", "change_id", "refused", "cap"];

pub fn save_step_part(
    local: Option<&SavedLocal>,
    finished: Option<&PendingMove>,
    checkout: Option<&str>,
) -> (Vec<String>, Vec<(String, OutValue)>) {
    match local {
        Some(local) => {
            let (formatted, finished) = (local.formatted.as_ref(), local.finished.as_ref());
            let moved = local.moved.as_deref();
            let saved = match checkout {
                Some(branch) => checkout_save_report(branch, &local.saved, formatted, finished, moved),
                None => save_report(&local.saved, formatted, finished, moved, None),
            };
            let kept =
                SAVE_FIELDS.iter().filter_map(|name| saved.fields.iter().find(|(key, _)| key == name).cloned()).collect();
            (saved.lines, kept)
        }
        None => {
            let lines = match checkout {
                Some(branch) => finished.map(|left| checkout_finished_move_line(branch, left)).into_iter().collect(),
                None => finished_move_part(finished).0,
            };
            (lines, Vec::new())
        }
    }
}
