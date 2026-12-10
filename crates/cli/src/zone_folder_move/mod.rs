//! The zone-folder move: a zone folder brought from the commit it stands on to its zone branch's tip, its outcome in
//! the cli's words and the next parts that clear it; shared by `ccwuji after-publish` and `ccwuji folder refresh`,
//! which also moves it onto and back from a partner merge (`ccwuji commit-files` uses find_zone_old and zone_values;
//! `ccwuji resolve` in a zone folder brings it on with its own bring_resolved_folder and reports it with
//! zone_folder_lines and zone_folder_not_moved).
//! A zone-moving verb brings the folder on a moved zone branch along or leaves it on its partner merge
//! (bring_or_leave, FollowedFolder): after-publish for each zone it moved, `ccwuji join` and `ccwuji restore` through
//! follow_zone_folder, which say what became of it with followed_folder_note.

mod bring_or_leave;
mod bring_zone_folder;
mod find_zone_old;
mod folder_part;
mod folder_parts;
mod follow_zone_folder;
mod followed_folder;
mod followed_folder_note;
mod folder_refusal;
mod move_zone_folder;
mod zone_folder_lines;
mod zone_folder_not_moved;
mod zone_folder_on_branch;
mod zone_folder_outcome;
mod zone_old;
mod zone_values;

#[cfg(test)]
mod find_zone_old_tests;
#[cfg(test)]
mod folder_part_tests;
#[cfg(test)]
mod followed_folder_note_tests;
#[cfg(test)]
mod zone_folder_lines_tests;
#[cfg(test)]
mod zone_folder_not_moved_tests;
#[cfg(test)]
mod zone_folder_on_branch_tests;
#[cfg(test)]
mod zone_values_tests;

pub(crate) use bring_or_leave::bring_or_leave;
pub(crate) use bring_zone_folder::bring_zone_folder;
pub(crate) use find_zone_old::find_zone_old;
pub(crate) use folder_part::folder_part;
pub(crate) use folder_parts::FOLDER_PARTS;
pub(crate) use follow_zone_folder::follow_zone_folder;
pub(crate) use followed_folder::FollowedFolder;
pub(crate) use followed_folder_note::followed_folder_note;
pub(crate) use folder_refusal::FolderRefusal;
pub(crate) use move_zone_folder::move_zone_folder;
pub(crate) use zone_folder_lines::zone_folder_lines;
pub(crate) use zone_folder_not_moved::zone_folder_not_moved;
pub(crate) use zone_folder_on_branch::zone_folder_on_branch;
pub(crate) use zone_folder_outcome::ZoneFolderOutcome;
pub(crate) use zone_old::ZoneOld;
pub(crate) use zone_values::zone_values;
