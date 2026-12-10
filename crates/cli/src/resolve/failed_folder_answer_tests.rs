//! failed_folder_answer: SPEC-cli 03 "In a zone folder", Failed: the not-moved line names where the index stands
//! (one row per IndexAt, and each git step that leaves it as the first run left it), and the next restores the index
//! of every conflicted path, the pause's files then resolved, first seen first with no repeats, from the old tip.
//! Unit tests: failed_folder_answer is pure; every expected text is written out by hand.

use std::path::{Path, PathBuf};

use gitio::Oid;

use super::{failed_folder_answer, IndexAt};

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const E: &str = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";

/// A row: its name, the why, where the index stands, the conflicted paths (files then resolved), then the line and
/// next expected.
type Row = (&'static str, &'static str, IndexAt, Vec<&'static str>, &'static str, &'static str);

#[test]
fn failed_folder_answer_names_the_index_and_restores_every_conflicted_path() {
    let files_then_resolved = vec!["src/file", "src/shared", "src/older", "src/shared"];
    let restore_three = "git restore --staged --source=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa -- src/file src/shared \
                         src/older, then ccwuji folder refresh /w/zone-b --actor <name>";
    let rows: Vec<Row> = vec![
        (
            "move failed, reset held",
            "git could not move its files and index",
            IndexAt::OldTip,
            files_then_resolved.clone(),
            "zone folder /w/zone-b not moved: git could not move its files and index; its index is back at the zone's \
             old tip aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            restore_three,
        ),
        (
            "reset failed",
            "git could not set its index back to the zone's old tip aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            IndexAt::FolderTree,
            files_then_resolved.clone(),
            "zone folder /w/zone-b not moved: git could not set its index back to the zone's old tip \
             aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa; its index is at the resolved tree \
             eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee",
            restore_three,
        ),
        (
            "before set_index",
            "git could not read its index",
            IndexAt::AsFirstRunLeft,
            files_then_resolved.clone(),
            "zone folder /w/zone-b not moved: git could not read its index; its index is as the first run left it",
            restore_three,
        ),
        (
            "commit read failed",
            "git could not read commit cccccccccccccccccccccccccccccccccccccccc",
            IndexAt::AsFirstRunLeft,
            files_then_resolved.clone(),
            "zone folder /w/zone-b not moved: git could not read commit cccccccccccccccccccccccccccccccccccccccc; its \
             index is as the first run left it",
            restore_three,
        ),
        (
            "set_index failed",
            "git could not set its index to the resolved tree eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee",
            IndexAt::AsFirstRunLeft,
            files_then_resolved,
            "zone folder /w/zone-b not moved: git could not set its index to the resolved tree \
             eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee; its index is as the first run left it",
            restore_three,
        ),
        (
            "files then resolved, first seen, no repeats",
            "git could not move its files and index",
            IndexAt::OldTip,
            vec!["b/two", "a/one", "b/two", "a/one", "c/three", "b/two"],
            "zone folder /w/zone-b not moved: git could not move its files and index; its index is back at the zone's \
             old tip aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "git restore --staged --source=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa -- b/two a/one c/three, then \
             ccwuji folder refresh /w/zone-b --actor <name>",
        ),
    ];
    let (old, folder_tree) = (Oid::parse(A).expect("an id"), Oid::parse(E).expect("an id"));
    for (name, why, index_at, conflicted, line, next) in rows {
        let conflicted: Vec<PathBuf> = conflicted.into_iter().map(PathBuf::from).collect();
        let answer = failed_folder_answer(Path::new("/w/zone-b"), why, index_at, &old, &folder_tree, &conflicted);
        assert_eq!(answer, (line.to_string(), next.to_string()), "{name}");
    }
}
