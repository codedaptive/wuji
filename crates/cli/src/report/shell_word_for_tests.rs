// codechi:test zut
//! shell_word_for: a word of only safe characters prints unchanged on both platforms; any other word, the empty word
//! included, prints in single quotes, an embedded quote as '\'' for a POSIX shell and '' for PowerShell. Unit tests:
//! shell_word_for is pure; every expected text is written out by hand from SPEC-cli 01 "Output".

use super::shell_word_for;

#[test]
fn shell_word_for_quotes_only_a_word_that_needs_it_per_platform() {
    let rows: [(&str, &str, bool, &str); 20] = [
        ("plain path, posix", "src/file", false, "src/file"),
        ("plain path, windows", "src/file", true, "src/file"),
        ("a space, posix", "src/a b", false, "'src/a b'"),
        ("a space, windows", "src/a b", true, "'src/a b'"),
        ("a single quote, posix", "it's", false, r"'it'\''s'"),
        ("a single quote, windows", "it's", true, "'it''s'"),
        ("the empty word, posix", "", false, "''"),
        ("the empty word, windows", "", true, "''"),
        ("every safe punctuation", "a-b_c.d/e,f:g@h=i+j%k", false, "a-b_c.d/e,f:g@h=i+j%k"),
        ("letters and digits", "Zone2", false, "Zone2"),
        ("two single quotes", "'x'", false, r"''\''x'\'''"),
        ("a dollar", "a$b", false, "'a$b'"),
        ("a non-ASCII letter", "café", false, "'café'"),
        ("a tab", "a\tb", false, "'a\tb'"),
        ("a newline", "a\nb", false, "'a\nb'"),
        ("a star", "*.rs", false, "'*.rs'"),
        ("a double quote", "say\"hi", false, "'say\"hi'"),
        ("a backslash path with a space, windows", r"C:\w\zone b", true, r"'C:\w\zone b'"),
        ("a backslash path, windows", r"C:\x", true, r"'C:\x'"),
        ("two single quotes, windows", "'x'", true, "'''x'''"),
    ];
    for (name, word, windows, expected) in rows {
        assert_eq!(shell_word_for(word, windows), expected, "{name}");
    }
}
