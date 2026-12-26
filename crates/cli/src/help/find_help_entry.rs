use super::{verb_rows, HelpEntry, LANDING_ROW_NAME, OPERATOR_ROW_NAME};

pub fn find_help_entry(name: &str) -> Option<&'static HelpEntry> {
    if name == OPERATOR_ROW_NAME || name == LANDING_ROW_NAME {
        return None;
    }
    verb_rows(name).next().map(|(_, entry)| entry)
}
