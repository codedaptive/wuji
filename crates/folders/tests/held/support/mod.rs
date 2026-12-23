mod fixture;
mod fixture_new;
mod run_output;
mod run;
#[cfg(unix)]
mod shim_child;
#[cfg(unix)]
mod git_words;
mod write;
mod setup;

pub use fixture::Fixture;
pub use run_output::run_output;
pub use run::run;
#[cfg(unix)]
pub use shim_child::shim_child;
#[cfg(unix)]
pub use git_words::GIT_WORDS;
pub use write::write;
pub use setup::setup;

macro_rules! folder_log {
    ($fixture:expr) => {
        $crate::support::folder_log!(&$fixture.git, &$fixture.common)
    };
    ($git:expr, $common:expr) => {
        &oplog::Log::new($git, oplog::Files::at($common).store())
    };
}
pub(crate) use folder_log;
