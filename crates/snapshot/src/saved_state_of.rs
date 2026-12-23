use wuji_api::{FileSystem, GitFolder, GitHistory, GitObjects, GitRefs, GitRepo};
use crate::decide_snapshot::decide_snapshot;
use crate::folder_tree::folder_tree;
use crate::read_previous_snapshot::read_previous_snapshot;
use crate::snapshot_decision::SnapshotDecision;
use crate::snapshot_ref_name::snapshot_ref_name;
use crate::{SavedState, SnapshotError, SnapshotTarget};

pub(crate) fn saved_state_of<G>(
    git: &G,
    fs: &dyn FileSystem,
    target: &SnapshotTarget,
    extra_folders: &[String],
    size_cap: u64,
) -> Result<SavedState, SnapshotError>
where
    G: GitRepo + GitObjects + GitHistory + GitFolder + GitRefs + ?Sized,
{
    let refname = snapshot_ref_name(target)?;
    let (_, tree, refused) = folder_tree(git, fs, extra_folders, size_cap)?;
    let previous = read_previous_snapshot(git, &refname)?;
    let saved = matches!(decide_snapshot(&tree, previous.as_ref()), SnapshotDecision::Unchanged(_));
    Ok(SavedState { saved, tree, refused })
}
