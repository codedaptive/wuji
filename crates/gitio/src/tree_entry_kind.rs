//! TreeEntryKind: what a tree entry is, by its mode, as Git::tree_entry_kind answers it.

/// One kind per tree entry mode git writes, so a file, an executable file and a link are told apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeEntryKind {
    /// Mode 100644: a file.
    File,
    /// Mode 100755: an executable file.
    ExecutableFile,
    /// Mode 120000: a link, never followed.
    Link,
    /// Mode 160000: a nested repository (a submodule's gitlink).
    NestedRepository,
    /// Mode 040000: a folder.
    Folder,
}
