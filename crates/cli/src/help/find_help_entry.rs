use super::{HelpEntry, HelpGroup, HELP_GROUPS, LANDING_ROW_NAME, OPERATOR_ROW_NAME};

pub fn find_help_entry(name: &str) -> Option<(&'static HelpGroup, &'static HelpEntry)> {
    if name == OPERATOR_ROW_NAME || name == LANDING_ROW_NAME {
        return None;
    }
    HELP_GROUPS
        .iter()
        .find_map(|group| group.entries.iter().find(|entry| entry.name == name).map(|entry| (group, entry)))
}
