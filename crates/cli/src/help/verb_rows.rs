use super::{HelpEntry, HelpGroup, HELP_GROUPS};

pub fn verb_rows(name: &str) -> impl Iterator<Item = (&'static HelpGroup, &'static HelpEntry)> + '_ {
    HELP_GROUPS
        .iter()
        .flat_map(|group| group.entries.iter().map(move |row| (group, row)))
        .filter(move |(_, row)| row.name == name)
}
