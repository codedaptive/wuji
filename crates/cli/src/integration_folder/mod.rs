//! The integration folder: the worktree on the integration branch, found from git, moved after a verb moves that
//! branch, a move a stopped run left undone finished by the next land, back-out or publish, and its report
//! lines and refusal in the cli's own words, the report of a move the op log's lock refused, the report of a read that
//! failed before the move, and the integration branch's tip as land and publish read it: a missing branch is refused
//! when read before the verb writes anything, and a failure when read after.

mod finish_stopped_move;
mod finished_move;
mod folder_move_refusal_report;
mod integration_folder;
mod integration_folder_line;
mod integration_move_error_report;
mod integration_move_lock_report;
mod integration_move_stopped;
mod integration_tip;
mod integration_tip_answer;
mod last_integration_old;
mod move_block;
mod move_integration_folder;
mod note_finished_move;
mod refused_move_next;
mod stopped_before_move;
mod tip_read;

#[cfg(test)]
mod folder_move_refusal_report_tests;
#[cfg(test)]
mod integration_folder_line_tests;
#[cfg(test)]
mod integration_move_error_report_tests;
#[cfg(test)]
mod integration_move_lock_report_tests;
#[cfg(test)]
mod integration_move_stopped_tests;
#[cfg(test)]
mod integration_tip_answer_tests;
#[cfg(test)]
mod last_integration_old_tests;
#[cfg(test)]
mod note_finished_move_tests;
#[cfg(test)]
mod stopped_before_move_tests;

pub(crate) use finish_stopped_move::finish_stopped_move;
pub(crate) use finished_move::FinishedMove;
pub(crate) use folder_move_refusal_report::folder_move_refusal_report;
pub(crate) use integration_folder::integration_folder;
pub(crate) use integration_folder_line::integration_folder_line;
pub(crate) use integration_move_error_report::integration_move_error_report;
pub(crate) use integration_move_lock_report::integration_move_lock_report;
pub(crate) use integration_move_stopped::integration_move_stopped;
pub(crate) use integration_tip::integration_tip;
use integration_tip_answer::integration_tip_answer;
pub(crate) use last_integration_old::last_integration_old;
pub(crate) use move_block::MoveBlock;
pub(crate) use move_integration_folder::move_integration_folder;
pub(crate) use note_finished_move::note_finished_move;
pub(crate) use refused_move_next::RefusedMoveNext;
pub(crate) use stopped_before_move::stopped_before_move;
pub(crate) use tip_read::TipRead;
