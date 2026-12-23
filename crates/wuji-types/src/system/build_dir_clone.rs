#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuildDirClone {
    Shared { dir: String },
    Copied { dir: String },
    Absent { dir: String },
    Kept { dir: String },
    Refused { dir: String, why: String },
}
