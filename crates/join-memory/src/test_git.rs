use git_memory::GitMemory;

pub(crate) mod commit;
pub(crate) mod none;
pub(crate) mod oid;
pub(crate) mod set_ref;

pub(crate) fn test_git() -> GitMemory {
    GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" })
}
