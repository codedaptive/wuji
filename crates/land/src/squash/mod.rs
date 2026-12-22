//! squash: a zone's changes squashed onto origin as one commit at `refs/wuji/squash/<zone>` with the commit hooks
//! run (squash_with_commit_hooks_settling, which also settles receipt paths, through Git::commit_with_hooks), with
//! its message, trailers, change-ID choice and repeat decision, whether that squash merges into integration
//! (would_merge_settling), and a squash commit read back as a Squash.

mod caller_squash_message;
mod check_attr_source;
mod choose_change_id;
mod commit_squash;
mod commit_subject;
mod extend_settled;
mod git_error_from_join;
mod hooked_commit_squash_error;
mod hooked_commit_squash_error_from;
mod hooked_message_reads_back;
mod hooked_squash_commit;
mod is_request_squash;
mod land_refs;
mod last_trailer_value;
mod new_squash;
mod prior_squash;
mod read_prior_squash;
mod read_squash;
mod read_tip;
mod read_wuji_request;
mod record_squash;
mod request_commits;
mod request_squash_name;
mod request_squash_ref;
mod same_squash;
mod squash_answer;
mod squash_applied;
mod squash_base;
mod squash_bounds;
mod squash_commit;
mod squash_error;
mod squash_error_display;
mod squash_error_error;
mod squash_from_parts;
mod squash_inputs;
mod squash_message;
mod squash_message_requests;
mod squash_op;
mod squash_ref;
mod squash_request;
mod squash_requests;
mod squash_step;
mod squash_trailer_pairs;
mod squash_type;
mod squash_with_commit_hooks_settling;
mod would_merge_answer;
mod would_merge_from;
mod would_merge_settling;
mod wuji_squash_request_key;

#[cfg(test)]
mod caller_squash_message_tests;
#[cfg(test)]
mod choose_change_id_tests;
#[cfg(test)]
mod commit_subject_tests;
#[cfg(test)]
mod extend_settled_tests;
#[cfg(test)]
mod git_error_from_join_tests;
#[cfg(test)]
mod hooked_commit_squash_error_from_tests;
#[cfg(test)]
mod hooked_message_reads_back_tests;
#[cfg(test)]
mod is_request_squash_tests;
#[cfg(test)]
mod last_trailer_value_tests;
#[cfg(test)]
mod request_squash_name_tests;
#[cfg(test)]
mod request_squash_ref_tests;
#[cfg(test)]
mod same_squash_tests;
#[cfg(test)]
mod squash_applied_tests;
#[cfg(test)]
mod squash_error_display_tests;
#[cfg(test)]
mod squash_error_error_tests;
#[cfg(test)]
mod squash_from_parts_tests;
#[cfg(test)]
mod squash_message_requests_tests;
#[cfg(test)]
mod squash_message_tests;
#[cfg(test)]
mod squash_op_tests;
#[cfg(test)]
mod squash_ref_tests;
#[cfg(test)]
mod squash_requests_tests;
#[cfg(test)]
mod squash_trailer_pairs_tests;
#[cfg(test)]
mod would_merge_from_tests;

pub use hooked_commit_squash_error::HookedCommitSquashError;
pub use is_request_squash::is_request_squash;
pub use land_refs::LandRefs;
pub use read_squash::read_squash;
pub use squash_answer::SquashAnswer;
pub use squash_error::SquashError;
pub use squash_type::Squash;
pub use squash_with_commit_hooks_settling::squash_with_commit_hooks_settling;
pub use would_merge_settling::would_merge_settling;
pub use would_merge_answer::WouldMerge;

pub(crate) use caller_squash_message::caller_squash_message;
pub(crate) use check_attr_source::check_attr_source;
pub(crate) use choose_change_id::choose_change_id;
pub(crate) use commit_squash::commit_squash;
pub(crate) use commit_subject::commit_subject;
pub(crate) use extend_settled::extend_settled;
pub(crate) use git_error_from_join::git_error_from_join;
pub(crate) use hooked_message_reads_back::hooked_message_reads_back;
pub(crate) use hooked_squash_commit::hooked_squash_commit;
pub(crate) use last_trailer_value::last_trailer_value;
pub(crate) use new_squash::NewSquash;
pub(crate) use prior_squash::PriorSquash;
pub(crate) use read_prior_squash::read_prior_squash;
pub(crate) use read_tip::read_tip;
pub(crate) use read_wuji_request::read_wuji_request;
pub(crate) use record_squash::record_squash;
pub(crate) use request_commits::request_commits;
pub(crate) use request_squash_name::request_squash_name;
pub(crate) use request_squash_ref::request_squash_ref;
pub(crate) use same_squash::same_squash;
pub(crate) use squash_applied::squash_applied;
pub(crate) use squash_base::squash_base;
pub(crate) use squash_bounds::squash_bounds;
pub(crate) use squash_commit::squash_commit;
pub(crate) use squash_from_parts::squash_from_parts;
pub(crate) use squash_inputs::SquashInputs;
pub(crate) use squash_message::squash_message;
pub(crate) use squash_message_requests::squash_message_requests;
pub(crate) use squash_op::squash_op;
pub(crate) use squash_ref::squash_ref;
pub(crate) use squash_request::SquashRequest;
pub(crate) use squash_requests::squash_requests;
pub(crate) use squash_step::SquashStep;
pub(crate) use squash_trailer_pairs::squash_trailer_pairs;
pub(crate) use would_merge_from::would_merge_from;
pub(crate) use wuji_squash_request_key::WUJI_SQUASH_REQUEST_KEY;
