// codechi:test zut
//! tokens_saved_env: `1` on, `0` off, every other value and none do not answer.

use std::ffi::OsStr;

use super::tokens_saved_env;

#[test]
fn tokens_saved_env_values() {
    let rows: [(Option<&str>, Option<bool>); 8] = [
        (Some("1"), Some(true)),
        (Some("0"), Some(false)),
        (None, None),
        (Some(""), None),
        (Some("yes"), None),
        (Some("true"), None),
        (Some(" 1"), None),
        (Some("01"), None),
    ];
    let failures: Vec<_> = rows
        .into_iter()
        .filter(|(value, expected)| tokens_saved_env(value.map(OsStr::new)) != *expected)
        .collect();
    assert!(failures.is_empty(), "rows that differ: {failures:?}");
}
