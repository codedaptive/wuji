mod check_protected_branch;
mod promote_error;
mod promote_error_display;
mod promote_error_source;
mod promoted;

pub use check_protected_branch::check_protected_branch;
pub use promote_error::PromoteError;
pub use promoted::Promoted;

#[cfg(test)]
mod check_protected_branch_tests;
#[cfg(test)]
mod promote_error_display_tests;
#[cfg(test)]
mod promote_error_source_tests;
