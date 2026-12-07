//! Presence: whether a Wuji folder is present, gone with evidence, or unreachable (SPEC-folders WO-folders-8).

mod folder_presence;
mod gone_evidence;
mod presence;
mod presence_decision;
mod read_root_answer;
mod root_answer;
mod unreachable_root;
#[cfg(unix)]
mod volume_of_unix;
#[cfg(windows)]
mod volume_of_windows;
mod walk_answer;
mod walk_up;

#[cfg(test)]
mod presence_decision_tests;

pub use folder_presence::folder_presence;
pub use gone_evidence::GoneEvidence;
pub use presence::Presence;
pub(crate) use presence_decision::presence_decision;
pub(crate) use read_root_answer::read_root_answer;
pub(crate) use root_answer::RootAnswer;
pub(crate) use unreachable_root::unreachable_root;
#[cfg(unix)]
pub(crate) use volume_of_unix::volume_of;
#[cfg(windows)]
pub(crate) use volume_of_windows::volume_of;
pub(crate) use walk_answer::WalkAnswer;
pub(crate) use walk_up::walk_up;
