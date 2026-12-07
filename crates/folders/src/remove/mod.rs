//! Removing a request folder once its work has joined, present or gone: its worktree, its branch and its snapshot ref.

mod attempts_refusal;
mod delete_folder_refs;
mod folder_state;
mod listed_worktree;
mod remove;
mod remove_op;
mod remove_step;
mod remove_step_for;
mod removed;
mod repeat_step;
mod repeat_step_for;
mod step_refusal;
mod unsaved_refusal;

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

pub use remove::remove;
pub(crate) use remove_op::remove_op;
pub(crate) use remove_step::RemoveStep;
pub use removed::Removed;
pub(crate) use repeat_step::RepeatStep;
