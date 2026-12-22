use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BaselineQuery {
    LogPatches {
        range: String,
        paths: Vec<PathBuf>,
    },
    Diff {
        a: String,
        b: String,
        paths: Vec<PathBuf>,
    },
    DiffHead {
        paths: Vec<PathBuf>,
    },
    Status {
        paths: Vec<PathBuf>,
    },
}
