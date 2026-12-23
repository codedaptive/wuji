use git_memory::GitMemory;

pub(crate) fn test_git() -> GitMemory {
    GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" })
}
