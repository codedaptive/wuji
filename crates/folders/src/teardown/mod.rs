//! Teardown: removing folders, present or gone, in one journalled op whose step takes each lock file off, sets a
//! named present folder aside, and has git remove the worktree; then deleting the folders set aside once no lock is
//! held (SPEC-folders WO-folders-8 "The teardown's order", "Set aside").

mod apply_teardown;
mod apply_teardown_set_aside;
mod apply_teardown_with;
mod decode_set_aside_record;
mod delete_set_aside;
mod encode_set_aside_record;
mod finish_set_aside;
mod folder_git_error;
mod name_set_aside;
mod read_set_aside_record;
mod set_aside;
mod set_aside_file;
mod set_aside_folder;
mod set_aside_left;
mod set_aside_path;
mod set_aside_unchecked;
mod set_aside_record;
mod step_why;
mod tear_down_folders;
mod teardown;
mod teardown_for;
mod teardown_values;
mod write_set_aside_record;

#[cfg(test)]
mod decode_set_aside_record_tests;
#[cfg(test)]
mod encode_set_aside_record_tests;
#[cfg(test)]
mod folder_git_error_tests;
#[cfg(test)]
mod set_aside_file_tests;
#[cfg(test)]
mod set_aside_path_tests;
#[cfg(test)]
mod step_why_tests;
#[cfg(test)]
mod teardown_values_tests;

pub(crate) use apply_teardown::apply_teardown;
pub(crate) use apply_teardown_set_aside::apply_teardown_set_aside;
pub(crate) use apply_teardown_with::apply_teardown_with;
pub(crate) use decode_set_aside_record::decode_set_aside_record;
pub(crate) use delete_set_aside::delete_set_aside;
pub(crate) use encode_set_aside_record::encode_set_aside_record;
pub use finish_set_aside::finish_set_aside;
pub(crate) use folder_git_error::folder_git_error;
pub(crate) use name_set_aside::name_set_aside;
pub(crate) use read_set_aside_record::read_set_aside_record;
pub use set_aside::SetAside;
pub(crate) use set_aside_file::set_aside_file;
pub(crate) use set_aside_folder::set_aside_folder;
pub use set_aside_left::SetAsideLeft;
pub(crate) use set_aside_path::set_aside_path;
pub(crate) use set_aside_unchecked::set_aside_unchecked;
pub(crate) use set_aside_record::SetAsideRecord;
pub(crate) use step_why::step_why;
pub(crate) use tear_down_folders::tear_down_folders;
pub(crate) use teardown::Teardown;
pub(crate) use teardown_for::teardown_for;
pub(crate) use teardown_values::teardown_values;
pub(crate) use write_set_aside_record::write_set_aside_record;
