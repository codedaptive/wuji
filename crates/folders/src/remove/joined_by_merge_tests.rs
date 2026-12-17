// codechi:test zut
//! joined_by_merge: the joined decision as data, from the conflicted paths and the paths that differ from the zone
//! tip's tree, against the receipts matcher (SPEC-folders WO-folders-5 "Tests").

use std::path::{Path, PathBuf};

use super::joined_by_merge::joined_by_merge;

fn paths(names: &[&str]) -> Vec<PathBuf> {
    names.iter().map(PathBuf::from).collect()
}

fn receipts(path: &Path) -> bool {
    path.starts_with("kit/receipts")
}

fn nothing(_: &Path) -> bool {
    false
}

/// A row: its name, the conflicted paths, the differing paths, the receipts matcher and whether the branch is joined.
type Row = (&'static str, &'static [&'static str], &'static [&'static str], fn(&Path) -> bool, bool);

#[test]
fn joined_decision_as_data() {
    let rows: [Row; 5] = [
        ("nothing conflicted or differing", &[], &[], receipts, true),
        ("only receipt paths", &["kit/receipts/a"], &["kit/receipts/a", "kit/receipts/b"], receipts, true),
        ("a non-receipt path differing", &[], &["kit/receipts/a", "kit/file"], receipts, false),
        ("a non-receipt path conflicted", &["kit/file"], &["kit/receipts/a"], receipts, false),
        ("a matcher that matches nothing", &[], &["kit/receipts/a"], nothing, false),
    ];
    for (name, conflicted, differing, matcher, joined) in rows {
        assert_eq!(joined_by_merge(&paths(conflicted), &paths(differing), &matcher), joined, "{name}");
    }
}
