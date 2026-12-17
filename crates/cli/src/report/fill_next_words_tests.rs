// codechi:test zit
//! fill_next_words: each well-formed marked word is filled and every other character is kept as given, stray marks
//! and an unclosed open with its tail included; and a word next_word marked comes back exactly. Unit tests:
//! fill_next_words and next_word are pure; every expected text is written out by hand.

use super::{fill_next_words, next_word};

#[test]
fn fill_next_words_fills_each_marked_word() {
    let rows: [(&str, &str, &str); 9] = [
        ("no marks", "git add src/file", "git add src/file"),
        ("one word", "git add \u{FDD0}src/a b\u{FDD1} now", "git add <src/a b> now"),
        ("two words", "mv \u{FDD0}a b\u{FDD1} \u{FDD0}c d\u{FDD1}", "mv <a b> <c d>"),
        ("an empty marked word", "echo \u{FDD0}\u{FDD1} x", "echo <> x"),
        (
            "a stray close and a stray escape",
            "cd dir\u{FDD1} \u{FDD0}a b\u{FDD1} x\u{FDD2}",
            "cd dir\u{FDD1} <a b> x\u{FDD2}",
        ),
        ("an unclosed open", "cd \u{FDD0}my dir\u{FDD2} then", "cd \u{FDD0}my dir\u{FDD2} then"),
        ("an escaped close", "cd \u{FDD0}a\u{FDD2}\u{FDD1}b\u{FDD1} x", "cd <a\u{FDD1}b> x"),
        ("an escape ending an unclosed word", "cd \u{FDD0}ab\u{FDD2}", "cd \u{FDD0}ab\u{FDD2}"),
        ("an escaped escape and open", "\u{FDD0}\u{FDD2}\u{FDD2}\u{FDD2}\u{FDD0}\u{FDD1}", "<\u{FDD2}\u{FDD0}>"),
    ];
    for (name, next, expected) in rows {
        assert_eq!(fill_next_words(next, |w| format!("<{w}>")), expected, "{name}");
    }
}

#[test]
fn fill_next_words_gives_back_each_word_next_word_marked() {
    let words = [
        "src/file",
        "src/a b",
        "it's",
        "",
        "a\u{FDD0}b",
        "a\u{FDD1}b",
        "a\u{FDD2}b",
        "\u{FDD2}",
        "x\u{FDD0}\u{FDD1}\u{FDD2}y",
    ];
    for w in words {
        let next = format!("cd {} now", next_word(w));
        assert_eq!(fill_next_words(&next, str::to_string), format!("cd {w} now"), "{w:?}");
    }
}
