// codechi:test zut
//! snapshot_moved_lines: untouched with nothing moved; with a move, the moved line first, "nothing changed" made
//! "nothing else changed", and the closing line added only when asked and missing.

use super::snapshot_moved_lines;

const MOVED: &str = "the snapshot ref moved as the work was saved first";

/// moved, the lines given, closes, the lines expected.
type Row = (Option<&'static str>, &'static [&'static str], bool, &'static [&'static str]);

#[test]
fn snapshot_moved_lines_leads_with_the_move_and_closes() {
    let rows: [Row; 6] = [
        (None, &["a refusal", "nothing changed"], true, &["a refusal", "nothing changed"]),
        (None, &["a failure"], true, &["a failure"]),
        (Some(MOVED), &["a refusal", "nothing changed"], true, &[MOVED, "a refusal", "nothing else changed"]),
        (Some(MOVED), &["a refusal", "nothing changed"], false, &[MOVED, "a refusal", "nothing else changed"]),
        (Some(MOVED), &["a failure"], true, &[MOVED, "a failure", "nothing else changed"]),
        (Some(MOVED), &["was removed", "both are left"], false, &[MOVED, "was removed", "both are left"]),
    ];
    for (moved, lines, closes, expected) in rows {
        let lines: Vec<String> = lines.iter().map(ToString::to_string).collect();
        let expected: Vec<String> = expected.iter().map(ToString::to_string).collect();
        assert_eq!(snapshot_moved_lines(moved, lines.clone(), closes), expected, "{moved:?} {lines:?} {closes}");
    }
}
