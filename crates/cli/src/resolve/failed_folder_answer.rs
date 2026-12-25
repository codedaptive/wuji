//! failed_folder_answer: the line and the next of a zone folder resolve's Failed answer (SPEC-cli 03, "In a zone
//! folder", Failed).

use std::path::{Path, PathBuf};

use wuji_types::Oid;

use super::IndexAt;
use crate::report::next_word;

/// The line `zone folder <folder> not moved: <why>; <where its index stands>` (06's not-moved line, as
/// zone_folder_not_moved words it, then `index_at` with the zone's `old` tip or the resolved `folder_tree`), and the
/// next that puts the index of every `conflicted` path (first seen first, each once) back at `old`'s tree, files
/// untouched, then refreshes `folder`. In the next each path and the folder go in as a fill-in word
/// (report::next_word), so the printed next shows each as one shell word and --json shows it raw; the line is prose
/// and shows the folder as it stands.
pub(crate) fn failed_folder_answer(
    folder: &Path,
    why: &str,
    index_at: IndexAt,
    old: &Oid,
    folder_tree: &Oid,
    conflicted: &[PathBuf],
) -> (String, String) {
    let index = match index_at {
        IndexAt::OldTip => format!("its index is back at the zone's old tip {old}"),
        IndexAt::FolderTree => format!("its index is at the resolved tree {folder_tree}"),
        IndexAt::AsFirstRunLeft => "its index is as the first run left it".to_string(),
    };
    let mut paths: Vec<String> = Vec::new();
    for path in conflicted.iter().map(|path| path.display().to_string()) {
        if !paths.contains(&path) {
            paths.push(path);
        }
    }
    let line = format!("zone folder {} not moved: {why}; {index}", folder.display());
    let words: Vec<String> = paths.iter().map(|path| next_word(path)).collect();
    let next = format!(
        "git restore --staged --source={old} -- {}, then ccwuji folder refresh {} --actor <name>",
        words.join(" "),
        next_word(&folder.display().to_string())
    );
    (line, next)
}
