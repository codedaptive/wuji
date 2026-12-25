use wuji_api::{FileSystem, GitFolder, GitHistory, GitObjects, GitRefs, GitRepo};
use crate::saved_state_of::saved_state_of;
use wuji_types::{SavedState, SnapshotError, SnapshotTarget};

pub fn folder_saved_state<G>(
    git: &G,
    fs: &dyn FileSystem,
    target: &SnapshotTarget,
    extra_folders: &[String],
    size_cap: u64,
) -> Result<SavedState, SnapshotError>
where
    G: GitRepo + GitObjects + GitHistory + GitFolder + GitRefs + ?Sized,
{
    saved_state_of(git, fs, target, extra_folders, size_cap)
}
