// codechi:test zut
//! shell_word: quotes for the platform it was built for, an embedded quote as '\'' on Unix or '' on Windows; the rule
//! itself is pinned on both platforms in shell_word_for_tests. Unit tests: shell_word is pure; every expected text is
//! written out by hand.

use super::shell_word;

#[test]
fn shell_word_quotes_for_this_platform() {
    let expected = if cfg!(windows) { "'it''s'" } else { r"'it'\''s'" };
    assert_eq!(shell_word("it's"), expected);
}
