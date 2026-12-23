// codechi:test zut

use super::rescoped_lines;

#[test]
fn replaces_or_removes_no_change_claims() {
    let rows = [
        (
            vec!["first; nothing ran".to_string(), "second".to_string()],
            Some("nothing set aside"),
            vec!["first; nothing set aside".to_string(), "second".to_string()],
        ),
        (
            vec!["first".to_string(), "second; nothing ran".to_string()],
            Some("the build dirs were not cleared"),
            vec!["first".to_string(), "second; the build dirs were not cleared".to_string()],
        ),
        (
            vec!["nothing ran".to_string()],
            Some("nothing set aside"),
            vec!["nothing ran".to_string()],
        ),
        (vec!["nothing ran".to_string()], None, vec![]),
        (vec!["nothing changed".to_string()], None, vec![]),
        (vec!["x; nothing ran".to_string()], None, vec!["x".to_string()]),
        (vec!["y; nothing changed".to_string()], None, vec!["y".to_string()]),
        (vec!["plain".to_string()], None, vec!["plain".to_string()]),
        (
            vec!["z; nothing changed".to_string()],
            Some("nothing set aside"),
            vec!["z; nothing set aside".to_string()],
        ),
    ];
    for (row, (lines, scope, expected)) in rows.into_iter().enumerate() {
        assert_eq!(rescoped_lines(lines, scope), expected, "row {row}");
    }
}
