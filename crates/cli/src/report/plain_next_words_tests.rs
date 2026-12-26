// codechi:test zut

use super::plain_next_words;

#[test]
fn plain_next_words_gives_each_marked_word_raw() {
    let rows = [
        ("no marks", "git add src/file", "git add src/file"),
        ("a word with a space", "git add \u{FDD0}src/a b\u{FDD1} now", "git add src/a b now"),
        ("two words", "mv \u{FDD0}a b\u{FDD1} \u{FDD0}it's\u{FDD1}", "mv a b it's"),
        ("an escaped close", "cd \u{FDD0}a\u{FDD2}\u{FDD1}b\u{FDD1} x", "cd a\u{FDD1}b x"),
        ("a stray close", "cd dir\u{FDD1} now", "cd dir now"),
    ];
    for (name, text, expected) in rows {
        assert_eq!(plain_next_words(text), expected, "{name}");
    }
}
