#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeEntryKind {
    File,
    ExecutableFile,
    Link,
    NestedRepository,
    Folder,
}
