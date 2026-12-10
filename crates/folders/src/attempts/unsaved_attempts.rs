//! The attempts a keep or a drop would discard without the caller's saved mark.

use std::path::PathBuf;

use super::Attempt;

/// In k order, the folder of every attempt in `attempts` other than attempt `except` that has a folder and is not
/// listed in `saved` as (its k, true). An attempt with no folder is never named: its files are already gone, so
/// nothing unsaved is left to lose.
pub(crate) fn unsaved_attempts(attempts: &[Attempt], saved: &[(u32, bool)], except: Option<u32>) -> Vec<PathBuf> {
    let mut sorted: Vec<&Attempt> = attempts.iter().collect();
    sorted.sort_by_key(|a| a.k);
    sorted
        .into_iter()
        .filter(|a| Some(a.k) != except && !saved.contains(&(a.k, true)))
        .filter_map(|a| a.folder.clone())
        .collect()
}
