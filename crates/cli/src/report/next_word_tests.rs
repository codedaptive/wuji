// codechi:test zut
//! next_word: a word that needs no quoting goes in unchanged; any other word, the empty one included, goes in
//! between the marks, with escape before each mark inside it. Unit tests: next_word is pure; every expected text
//! is written out by hand.

use super::next_word;

#[test]
fn next_word_marks_only_a_word_that_needs_quoting() {
    let rows: [(&str, &str, &str); 7] = [
        ("plain path", "src/file", "src/file"),
        ("a space", "src/a b", "\u{FDD0}src/a b\u{FDD1}"),
        ("a single quote", "it's", "\u{FDD0}it's\u{FDD1}"),
        ("the empty word", "", "\u{FDD0}\u{FDD1}"),
        ("a close mark", "a\u{FDD1}b", "\u{FDD0}a\u{FDD2}\u{FDD1}b\u{FDD1}"),
        ("an open mark", "a\u{FDD0}b", "\u{FDD0}a\u{FDD2}\u{FDD0}b\u{FDD1}"),
        ("an escape mark", "a\u{FDD2}b", "\u{FDD0}a\u{FDD2}\u{FDD2}b\u{FDD1}"),
    ];
    for (name, word, expected) in rows {
        assert_eq!(next_word(word), expected, "{name}");
    }
}
