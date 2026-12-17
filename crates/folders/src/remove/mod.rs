//! Removing a request folder once its work has joined, present or gone: its worktree, its branch and its snapshot ref,
//! a present folder set aside, and a branch the zone was rewritten under joined by git's merge of it. Also, for
//! uninit, removing every Wuji folder, and reading the folders uninit cannot read from files.

mod attempts_refusal;
mod branch_moved;
mod delete_folder_refs;
mod folder_left;
mod folder_state;
mod joined_by_merge;
mod listed_worktree;
mod listed_wuji_folders;
mod merged_into_zone;
mod order_every_folder;
mod refs_left;
mod remove_every_folder;
mod remove_every_op;
mod remove_folder;
mod remove_op;
mod remove_set_aside;
mod remove_step;
mod remove_step_for;
mod removed;
mod repeat_step;
mod repeat_step_for;
mod step_check;
mod step_refusal;
mod uninit_folder_checks;
mod unsaved_refusal;

#[cfg(test)]
mod joined_by_merge_tests;
#[cfg(test)]
mod order_every_folder_tests;
#[cfg(test)]
mod remove_every_op_tests;
#[cfg(test)]
mod remove_op_tests;
#[cfg(test)]
mod remove_step_for_tests;
#[cfg(test)]
mod repeat_step_for_tests;
#[cfg(test)]
mod step_refusal_tests;
#[cfg(test)]
mod unsaved_refusal_tests;

pub(crate) use attempts_refusal::attempts_refusal;
pub(crate) use branch_moved::branch_moved;
pub use folder_left::FolderLeft;
pub(crate) use folder_state::folder_state;
pub(crate) use listed_wuji_folders::listed_wuji_folders;
pub(crate) use listed_worktree::listed_worktree;
pub(crate) use refs_left::refs_left;
pub use remove_every_folder::remove_every_folder;
pub(crate) use remove_op::remove_op;
pub use remove_set_aside::remove_set_aside;
pub(crate) use remove_step::RemoveStep;
pub use removed::Removed;
pub(crate) use repeat_step::RepeatStep;
pub(crate) use step_check::step_check;
pub use uninit_folder_checks::uninit_folder_checks;
pub(crate) use unsaved_refusal::unsaved_refusal;
