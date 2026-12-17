// codechi:test zut
//! is_evidence_detail: details in and out of the rule (no `\n` and no `\r` anywhere), each row reported on its own.

use super::is_evidence_detail;

#[test]
fn is_evidence_detail_refuses_any_line_break() {
    let rows: [(&str, &str, bool); 9] = [
        ("empty", "", true),
        ("plain text", "tests passed", true),
        ("spaces and tabs", "ran 12 tests\tall green ", true),
        ("newline alone", "\n", false),
        ("carriage return alone", "\r", false),
        ("crlf", "\r\n", false),
        ("break at the start", "\nall green", false),
        ("break in the middle", "all\rgreen", false),
        ("break at the end", "all green\n", false),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter(|(_, detail, expected)| is_evidence_detail(detail) != *expected)
        .map(|(row, detail, expected)| format!("{row}: {detail:?} expected {expected}"))
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
