use verbs::report::OutValue;

use crate::join::{finished_move_part, PendingMove};
use crate::save::{save_report, SavedLocal};

const SAVE_FIELDS: [&str; 6] = ["finished_move_from", "finished_move_to", "written", "change_id", "refused", "cap"];

pub fn save_step_part(
    local: Option<&SavedLocal>,
    finished: Option<&PendingMove>,
) -> (Vec<String>, Vec<(String, OutValue)>) {
    match local {
        Some(local) => {
            let saved = save_report(
                &local.saved,
                local.formatted.as_ref(),
                local.finished.as_ref(),
                local.moved.as_deref(),
                None,
            );
            let kept =
                SAVE_FIELDS.iter().filter_map(|name| saved.fields.iter().find(|(key, _)| key == name).cloned()).collect();
            (saved.lines, kept)
        }
        None => (finished_move_part(finished).0, Vec::new()),
    }
}
