// codechi:test zut
//! check_save_pattern: non-empty, no line break, spaces allowed; a refusal names the flag and the pattern.

use super::check_save_pattern;

#[test]
fn check_save_pattern_cases() {
    let rows: Vec<(&str, &str, Result<(), String>)> = vec![
        ("--save-refuse", "**/.env", Ok(())),
        ("--save-refuse", "a b", Ok(())),
        ("--save-refuse", "!**/.env.example", Ok(())),
        (
            "--save-refuse",
            "a\nb",
            Err("--save-refuse pattern \"a\\nb\": a pattern is non-empty with no line break".to_string()),
        ),
        (
            "--save-refuse",
            "a\rb",
            Err("--save-refuse pattern \"a\\rb\": a pattern is non-empty with no line break".to_string()),
        ),
        ("--save-refuse", "", Err("--save-refuse pattern \"\": a pattern is non-empty with no line break".to_string())),
        ("--receipts", "", Err("--receipts pattern \"\": a pattern is non-empty with no line break".to_string())),
    ];
    for (flag, pattern, expected) in rows {
        assert_eq!(check_save_pattern(flag, pattern), expected, "{flag} {pattern:?}");
    }
}
