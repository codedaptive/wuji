use wuji_types::at_or_under;
use wuji_types::named_roots;
use wuji_types::SavedPath;
use std::path::PathBuf;

pub(crate) fn committed_paths(saved: Vec<SavedPath>, named: &[PathBuf]) -> Vec<SavedPath> {
    if named.is_empty() {
        return saved;
    }
    let roots = named_roots(named);
    saved.into_iter().filter(|entry| at_or_under(&entry.path, &roots)).collect()
}
