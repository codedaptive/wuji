// codechi:test zut

use super::scoped_lines;

#[test]
fn scopes_only_lines_with_the_nothing_ran_suffix() {
    let rows = [
        (
            vec!["first; nothing ran".to_string(), "second".to_string()],
            "nothing set aside",
            vec!["first; nothing set aside".to_string(), "second".to_string()],
        ),
        (
            vec!["first".to_string(), "second; nothing ran".to_string()],
            "the build dirs were not cleared",
            vec!["first".to_string(), "second; the build dirs were not cleared".to_string()],
        ),
        (
            vec!["nothing ran".to_string()],
            "nothing set aside",
            vec!["nothing ran".to_string()],
        ),
    ];
    for (lines, scope, expected) in rows {
        assert_eq!(scoped_lines(lines, scope), expected);
    }
}
