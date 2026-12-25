mod folder_wait;
mod folders_wait_default;
mod wait_notice;

#[cfg(test)]
mod folder_wait_tests;
#[cfg(test)]
mod folders_wait_default_tests;

pub(crate) use folder_wait::folder_wait;
pub(crate) use folders_wait_default::FOLDERS_WAIT_DEFAULT;
pub(crate) use wait_notice::wait_notice;
