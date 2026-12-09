//! The binary's entry: the body of `ccwuji`, and the folders-lock bound it reads.

mod folders_wait_from;
mod main_entry;

#[cfg(test)]
mod folders_wait_from_tests;

pub(crate) use folders_wait_from::folders_wait_from;
pub use main_entry::main_entry;
