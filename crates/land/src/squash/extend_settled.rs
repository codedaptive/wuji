//! extend_settled: receipt paths settled by a later merge added to those settled before, each once, in the order
//! first settled. extend_settled_tests covers it.

use std::path::PathBuf;

/// Appends each path of `more` that `into` does not hold yet, in `more`'s order, so `into` keeps each path once, in
/// the order first settled.
pub(crate) fn extend_settled(into: &mut Vec<PathBuf>, more: Vec<PathBuf>) {
    for path in more {
        if !into.contains(&path) {
            into.push(path);
        }
    }
}
