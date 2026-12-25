mod squash_request_answer;
mod squash_request_error;
mod squash_request_error_display;
mod squash_request_error_from_hooked;
mod squash_request_error_from_part;
mod squash_request_error_from_squash;
mod squash_request_error_source;

pub use squash_request_answer::SquashRequestAnswer;
pub use squash_request_error::SquashRequestError;

#[cfg(test)]
mod squash_request_error_display_tests;
#[cfg(test)]
mod squash_request_error_from_hooked_tests;
#[cfg(test)]
mod squash_request_error_source_tests;
