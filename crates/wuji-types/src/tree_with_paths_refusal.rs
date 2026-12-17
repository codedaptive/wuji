use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeWithPathsRefusal {
    FolderInFrom { path: PathBuf },
    FolderInBase { path: PathBuf },
    Overlap { folder: PathBuf, inner: PathBuf },
    NotAsStored { path: PathBuf },
    Unusable { path: PathBuf },
}
