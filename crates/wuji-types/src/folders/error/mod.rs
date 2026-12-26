mod attempt_refs_left_text;
mod attempts_remain_text;
mod folder_error;
mod folder_error_display;
mod folder_error_source;
mod folder_text;
mod not_joined_text;
mod not_removed_unsaved_text;
mod orphan_error_text;
mod partly_removed_text;
mod plan_error;
mod plan_error_display;
mod record_error;
mod record_error_display;
mod removed_refs_left_text;

pub use folder_error::FolderError;
pub use plan_error::PlanError;
pub use record_error::RecordError;

#[cfg(test)]
mod attempt_refs_left_text_tests;
#[cfg(test)]
mod attempts_remain_text_tests;
#[cfg(test)]
mod folder_error_display_tests;
#[cfg(test)]
mod folder_error_source_tests;
#[cfg(test)]
mod folder_text_tests;
#[cfg(test)]
mod not_joined_text_tests;
#[cfg(test)]
mod not_removed_unsaved_text_tests;
#[cfg(test)]
mod orphan_error_text_tests;
#[cfg(test)]
mod partly_removed_text_tests;
#[cfg(test)]
mod plan_error_display_tests;
#[cfg(test)]
mod record_error_display_tests;
#[cfg(test)]
mod removed_refs_left_text_tests;
