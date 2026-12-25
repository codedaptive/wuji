use wuji_types::{SavedChange, SavedPath};
use wuji_types::PathKind;
use std::path::PathBuf;

pub(crate) fn saved_list(entries: Vec<(PathBuf, Option<PathKind>, Option<PathKind>)>) -> Vec<SavedPath> {
    let mut saved: Vec<SavedPath> = entries
        .into_iter()
        .filter_map(|(path, before, after)| {
            let change = match (is_file(before), is_file(after)) {
                (true, true) => SavedChange::Modified,
                (false, true) => SavedChange::Added,
                (true, false) => SavedChange::Deleted,
                (false, false) => return None,
            };
            Some(SavedPath { path, change })
        })
        .collect();
    saved.sort_by(|a, b| a.path.as_os_str().as_encoded_bytes().cmp(b.path.as_os_str().as_encoded_bytes()));
    saved
}

fn is_file(kind: Option<PathKind>) -> bool {
    matches!(kind, Some(PathKind::File | PathKind::Gitlink))
}
