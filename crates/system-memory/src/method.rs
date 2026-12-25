#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Method {
    Read,
    WriteWhole,
    WriteWholeExecutable,
    WriteLink,
    AppendLine,
    RemoveFile,
    Rename,
    CreateDirAll,
    List,
    Entry,
    RemoveTree,
    CloneTree,
    MeasureTree,
    FreeBytes,
    VolumeOf,
    Run,
}
