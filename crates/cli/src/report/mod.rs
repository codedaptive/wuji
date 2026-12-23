//! What a verb reports: its exit code, its outcome and lines, and the plain and --json forms of it; the report of
//! save, join or resolve failing in a step that may follow the snapshot ref's move, and the placing of
//! moved_before's line first in a report's lines, which all three share; and the refusal of a verb whose folder's
//! HEAD is unborn or detached (head_refusal), with the next the verbs take (repeat_head_refusal): save and an attempt
//! folder's snapshot in ccwuji folder keep and drop name their own next, and status, undo and ccwuji folder remove in
//! an attempt folder whose HEAD is unborn name the try branch (attempt_head_next); and the refusal of a verb whose
//! commit a pre-commit or commit-msg hook refused: hooked_commit_refusal_report for a Git::commit_with_hooks commit's
//! HookedCommitRefusal; the report of a verb whose commit git could not sign (commit_signing_report); the receipt
//! paths a merge answer settled (with_settled); and a next's fill-in words, marked in it (next_word, between
//! NEXT_WORD_MARKS) and filled per form (fill_next_words): quoted for this platform's shell in plain (shell_word,
//! through shell_word_for), raw in JSON; and the {path, why} object of a folder left behind (path_why_value); and the
//! next of a verb whose own folder is not a Wuji folder (OWN_NOT_A_FOLDER_NEXT); and the mark a next carries for the
//! command line as run, which the shell fills (THE_REPEAT).

mod attempt_head_next;
mod commit_signing_report;
mod exit_code;
mod failure_report;
mod fill_next_words;
mod head_refusal;
mod hooked_commit_refusal_report;
mod next_word;
mod next_word_marks;
mod out_value;
mod own_not_a_folder_next;
mod path_why_value;
mod prints_nothing;
mod render_json;
mod render_plain;
mod repeat_head_refusal;
mod report;
mod rescoped_lines;
mod shell_word;
mod shell_word_for;
mod snapshot_error_detail;
mod snapshot_step_failure;
mod the_repeat;
mod with_moved_first;
mod with_settled;

#[cfg(test)]
mod attempt_head_next_tests;
#[cfg(test)]
mod commit_signing_report_tests;
#[cfg(test)]
mod failure_report_tests;
#[cfg(test)]
mod fill_next_words_tests;
#[cfg(test)]
mod head_refusal_tests;
#[cfg(test)]
mod hooked_commit_refusal_report_tests;
#[cfg(test)]
mod next_word_tests;
#[cfg(test)]
mod own_not_a_folder_next_tests;
#[cfg(test)]
mod path_why_value_tests;
#[cfg(test)]
mod prints_nothing_tests;
#[cfg(test)]
mod render_json_tests;
#[cfg(test)]
mod render_plain_tests;
#[cfg(test)]
mod repeat_head_refusal_tests;
#[cfg(test)]
mod rescoped_lines_tests;
#[cfg(test)]
mod shell_word_tests;
#[cfg(test)]
mod shell_word_for_tests;
#[cfg(test)]
mod snapshot_error_detail_tests;
#[cfg(test)]
mod snapshot_step_failure_tests;
#[cfg(test)]
mod with_moved_first_tests;
#[cfg(test)]
mod with_settled_tests;

pub(crate) use attempt_head_next::attempt_head_next;
pub(crate) use commit_signing_report::commit_signing_report;
pub(crate) use exit_code::ExitCode;
pub(crate) use failure_report::failure_report;
pub(crate) use fill_next_words::fill_next_words;
pub(crate) use head_refusal::head_refusal;
pub(crate) use hooked_commit_refusal_report::hooked_commit_refusal_report;
pub(crate) use next_word::next_word;
use next_word_marks::NEXT_WORD_MARKS;
pub(crate) use out_value::OutValue;
pub(crate) use own_not_a_folder_next::OWN_NOT_A_FOLDER_NEXT;
pub(crate) use path_why_value::path_why_value;
pub(crate) use prints_nothing::prints_nothing;
pub(crate) use render_json::render_json;
pub(crate) use render_plain::render_plain;
pub(crate) use repeat_head_refusal::repeat_head_refusal;
pub(crate) use report::Report;
pub(crate) use rescoped_lines::rescoped_lines;
pub(crate) use shell_word::shell_word;
pub(crate) use shell_word_for::shell_word_for;
use snapshot_error_detail::snapshot_error_detail;
pub(crate) use snapshot_step_failure::snapshot_step_failure;
pub(crate) use the_repeat::THE_REPEAT;
pub(crate) use with_moved_first::with_moved_first;
pub(crate) use with_settled::with_settled;
