mod check_request_landing;
mod read_request_own_commits;
mod replay_request;
mod request_squash_commit;
mod request_taken_commits;
mod squash_request_answer;
mod squash_request_error;
mod squash_request_error_display;
mod squash_request_error_from_hooked;
mod squash_request_error_from_part;
mod squash_request_error_from_squash;
mod squash_request_error_source;
mod squash_request_with_commit_hooks;

#[cfg(test)]
mod request_taken_commits_tests;
#[cfg(test)]
mod squash_request_error_display_tests;
#[cfg(test)]
mod squash_request_error_from_hooked_tests;
#[cfg(test)]
mod squash_request_error_source_tests;

pub use squash_request_answer::SquashRequestAnswer;
pub use squash_request_error::SquashRequestError;
pub use squash_request_with_commit_hooks::squash_request_with_commit_hooks;

pub(crate) use check_request_landing::check_request_landing;
pub(crate) use read_request_own_commits::read_request_own_commits;
pub(crate) use replay_request::replay_request;
pub(crate) use request_squash_commit::request_squash_commit;
pub(crate) use request_taken_commits::request_taken_commits;
