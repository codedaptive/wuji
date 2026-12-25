// codechi:test rit
//! failed_folder_answer: SPEC-cli 03 "In a zone folder", Failed: the not-moved line names where the index stands
//! (one row per IndexAt, and each git step that leaves it as the first run left it), and the next restores the index
//! of every conflicted path, the pause's files then resolved, first seen first with no repeats, from the old tip, each
//! path and the folder a fill-in word in the next (the line shows the folder raw and is compared raw). Each next is
//! compared as a POSIX shell prints it (fill_next_words with shell_word_for for POSIX), so the rows hold on every
//! platform. Unit tests: failed_folder_answer is pure; every expected text is written out by hand.

use std::path::{Path, PathBuf};

use wuji_types::Oid;

use super::{failed_folder_answer, IndexAt};
use crate::report::shell_word_for;
use verbs::report::fill_next_words;

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const E: &str = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";
const ZONE_B: &str = "/w/zone-b";

/// A row: its name, the folder, the why, where the index stands, the conflicted paths (files then resolved), then the
/// line and next expected.
type Row = (&'static str, &'static str, &'static str, IndexAt, Vec<&'static str>, &'static str, &'static str);

#[test]
fn failed_folder_answer_names_the_index_and_restores_every_conflicted_path() {
    let files_then_resolved = vec!["src/file", "src/shared", "src/older", "src/shared"];
    let restore_three = "git restore --staged --source=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa -- src/file src/shared \
                         src/older, then ccwuji folder refresh /w/zone-b --actor <name>";
    let rows: Vec<Row> = vec![
        (
            "move failed, reset held",
            ZONE_B,
            "git could not move its files and index",
            IndexAt::OldTip,
            files_then_resolved.clone(),
            "zone folder /w/zone-b not moved: git could not move its files and index; its index is back at the zone's \
             old tip aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            restore_three,
        ),
        (
            "reset failed",
            ZONE_B,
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
            ZONE_B,
            "git could not read its index",
            IndexAt::AsFirstRunLeft,
            files_then_resolved.clone(),
            "zone folder /w/zone-b not moved: git could not read its index; its index is as the first run left it",
            restore_three,
        ),
        (
            "commit read failed",
            ZONE_B,
            "git could not read commit cccccccccccccccccccccccccccccccccccccccc",
            IndexAt::AsFirstRunLeft,
            files_then_resolved.clone(),
            "zone folder /w/zone-b not moved: git could not read commit cccccccccccccccccccccccccccccccccccccccc; its \
             index is as the first run left it",
            restore_three,
        ),
        (
            "set_index failed",
            ZONE_B,
            "git could not set its index to the resolved tree eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee",
            IndexAt::AsFirstRunLeft,
            files_then_resolved,
            "zone folder /w/zone-b not moved: git could not set its index to the resolved tree \
             eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee; its index is as the first run left it",
            restore_three,
        ),
        (
            "files then resolved, first seen, no repeats",
            ZONE_B,
            "git could not move its files and index",
            IndexAt::OldTip,
            vec!["b/two", "a/one", "b/two", "a/one", "c/three", "b/two"],
            "zone folder /w/zone-b not moved: git could not move its files and index; its index is back at the zone's \
             old tip aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "git restore --staged --source=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa -- b/two a/one c/three, then \
             ccwuji folder refresh /w/zone-b --actor <name>",
        ),
        (
            "a path with a space",
            ZONE_B,
            "git could not move its files and index",
            IndexAt::OldTip,
            vec!["src/a b", "src/plain"],
            "zone folder /w/zone-b not moved: git could not move its files and index; its index is back at the zone's \
             old tip aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "git restore --staged --source=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa -- 'src/a b' src/plain, then \
             ccwuji folder refresh /w/zone-b --actor <name>",
        ),
        (
            "a path with a single quote",
            ZONE_B,
            "git could not read its index",
            IndexAt::AsFirstRunLeft,
            vec!["src/it's"],
            "zone folder /w/zone-b not moved: git could not read its index; its index is as the first run left it",
            "git restore --staged --source=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa -- 'src/it'\\''s', then ccwuji \
             folder refresh /w/zone-b --actor <name>",
        ),
        (
            "a folder with a space, raw in the line, one word in the next",
            "/w/zone b",
            "git could not read its index",
            IndexAt::AsFirstRunLeft,
            vec!["src/file"],
            "zone folder /w/zone b not moved: git could not read its index; its index is as the first run left it",
            "git restore --staged --source=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa -- src/file, then ccwuji folder \
             refresh '/w/zone b' --actor <name>",
        ),
    ];
    let (old, folder_tree) = (Oid::parse(A).expect("an id"), Oid::parse(E).expect("an id"));
    for (name, folder, why, index_at, conflicted, line, next) in rows {
        let conflicted: Vec<PathBuf> = conflicted.into_iter().map(PathBuf::from).collect();
        let (got_line, got_next) =
            failed_folder_answer(Path::new(folder), why, index_at, &old, &folder_tree, &conflicted);
        let printed = fill_next_words(&got_next, |word| shell_word_for(word, false));
        assert_eq!((got_line, printed), (line.to_string(), next.to_string()), "{name}");
    }
}
