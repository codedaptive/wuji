use super::DirFd;

pub(crate) enum Entry {
    Dir(DirFd),
    File(DirFd),
    Symlink,
    Missing,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    Other(String),
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    Unreadable(String),
    Unseen(String),
}
