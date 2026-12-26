//! `ccwuji status`: the state it reports, the reads that fill it, the decisions it makes from that state,
//! its report, the git reads its savings are counted against, the next step it would give a verb that ends with
//! nothing to do, and its runner, for request folders and attempt folders, and its report in a zone folder
//! (zone_status_report).

mod attempt_status_next;
mod attempt_status_report;
mod base_status;
mod branch_reads;
mod branchless_request_line;
mod changed_or_untracked;
mod checkout_status;
mod checkout_status_report;
mod is_joined;
mod is_saved;
mod joined_from_reads;
mod left_out_paths;
mod missing_branch_report;
mod move_stalled;
mod next_as_status;
mod no_work_yet;
mod open_requests_for;
mod overlaps_with;
mod partner_moved;
mod prints_no_next;
mod progress_branch;
mod read_base_status;
mod read_branch_reads;
mod read_branch_tips;
mod read_checkout_status;
mod read_overlaps;
mod read_progress;
mod read_stalled_move;
mod read_status;
mod read_tips;
mod recovered_records;
mod ref_tip;
mod saved_state_report;
mod run_status;
mod status_fields;
mod status_lines;
mod status_next;
mod status_outcome;
mod status_phase;
mod status_phase_from_status_state;
mod status_queries;
mod status_report;
mod status_state;
mod with_base_status;
mod zone_status_report;

#[cfg(test)]
mod attempt_status_next_tests;
#[cfg(test)]
mod attempt_status_report_tests;
#[cfg(test)]
mod branchless_request_line_tests;
#[cfg(test)]
mod changed_or_untracked_tests;
#[cfg(test)]
mod checkout_status_report_tests;
#[cfg(test)]
mod is_joined_tests;
#[cfg(test)]
mod is_saved_tests;
#[cfg(test)]
mod joined_from_reads_tests;
#[cfg(test)]
mod left_out_paths_tests;
#[cfg(test)]
mod missing_branch_report_tests;
#[cfg(test)]
mod move_stalled_tests;
#[cfg(test)]
mod no_work_yet_tests;
#[cfg(test)]
mod open_requests_for_tests;
#[cfg(test)]
mod overlaps_with_tests;
#[cfg(test)]
mod partner_moved_tests;
#[cfg(test)]
mod prints_no_next_tests;
#[cfg(test)]
mod progress_branch_tests;
#[cfg(test)]
mod recovered_records_tests;
#[cfg(test)]
mod saved_state_report_tests;
#[cfg(test)]
mod status_fields_tests;
#[cfg(test)]
mod status_lines_keep_tests;
#[cfg(test)]
mod status_lines_tests;
#[cfg(test)]
mod status_next_tests;
#[cfg(test)]
mod status_outcome_tests;
#[cfg(test)]
mod status_phase_from_status_state_tests;
#[cfg(test)]
mod status_queries_tests;
#[cfg(test)]
mod status_report_tests;
#[cfg(test)]
mod with_base_status_tests;
#[cfg(test)]
mod zone_status_report_tests;

pub(crate) use attempt_status_next::attempt_status_next;
pub(crate) use attempt_status_report::attempt_status_report;
pub(crate) use base_status::BaseStatus;
pub(crate) use branch_reads::BranchReads;
pub(crate) use branchless_request_line::branchless_request_line;
pub(crate) use changed_or_untracked::changed_or_untracked;
pub(crate) use checkout_status::CheckoutStatus;
pub(crate) use checkout_status_report::checkout_status_report;
pub(crate) use is_joined::is_joined;
pub(crate) use is_saved::is_saved;
pub(crate) use joined_from_reads::joined_from_reads;
pub(crate) use left_out_paths::left_out_paths;
pub(crate) use missing_branch_report::missing_branch_report;
pub(crate) use move_stalled::move_stalled;
pub(crate) use next_as_status::next_as_status;
pub(crate) use no_work_yet::no_work_yet;
pub(crate) use open_requests_for::open_requests_for;
pub(crate) use overlaps_with::overlaps_with;
pub(crate) use partner_moved::partner_moved;
pub(crate) use prints_no_next::prints_no_next;
pub(crate) use progress_branch::progress_branch;
pub(crate) use read_base_status::read_base_status;
pub(crate) use read_branch_reads::read_branch_reads;
pub(crate) use read_branch_tips::read_branch_tips;
pub(crate) use read_checkout_status::read_checkout_status;
pub(crate) use read_overlaps::read_overlaps;
pub(crate) use read_progress::read_progress;
pub(crate) use read_stalled_move::read_stalled_move;
pub(crate) use read_status::read_status;
pub(crate) use read_tips::read_tips;
pub(crate) use recovered_records::recovered_records;
pub(crate) use ref_tip::ref_tip;
pub(crate) use saved_state_report::saved_state_report;
pub(crate) use run_status::run_status;
pub(crate) use status_fields::status_fields;
pub(crate) use status_lines::status_lines;
pub(crate) use status_next::status_next;
pub(crate) use status_outcome::status_outcome;
pub(crate) use status_phase::StatusPhase;
pub(crate) use status_queries::status_queries;
pub(crate) use status_report::status_report;
pub(crate) use status_state::StatusState;
pub(crate) use with_base_status::with_base_status;
pub(crate) use zone_status_report::zone_status_report;
