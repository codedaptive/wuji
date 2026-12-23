mod fixture;
mod fixture_new;
mod set_ref;
mod commit;
mod commit_paths;
mod write;
mod setup;
mod assert_ordinary;
mod assert_branch_op;

pub use fixture::Fixture;
pub use set_ref::set_ref;
pub use commit::commit;
pub use commit_paths::commit_paths;
pub use write::write;
pub use setup::setup;
pub use assert_ordinary::assert_ordinary;
pub use assert_branch_op::assert_branch_op;

macro_rules! folder_log {
    ($fixture:expr) => { &$fixture.log };
}
pub(crate) use folder_log;
