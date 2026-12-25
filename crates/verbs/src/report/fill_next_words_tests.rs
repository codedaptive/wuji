// codechi:test zit

use super::{fill_next_words, next_word};

#[test]
fn fill_next_words_fills_each_marked_word() {
    let rows: [(&str, &str, &str); 14] = [
        ("no marks", "git add src/file", "git add src/file"),
        ("one word", "git add \u{FDD0}src/a b\u{FDD1} now", "git add <src/a b> now"),
        ("two words", "mv \u{FDD0}a b\u{FDD1} \u{FDD0}c d\u{FDD1}", "mv <a b> <c d>"),
        ("an empty marked word", "echo \u{FDD0}\u{FDD1} x", "echo <> x"),
        (
            "a stray close and a stray escape",
            "cd dir\u{FDD1} \u{FDD0}a b\u{FDD1} x\u{FDD2}",
            "cd dir <a b> x",
        ),
        ("an unclosed open", "cd \u{FDD0}my dir\u{FDD2} then", "cd my dir then"),
        ("an escaped close", "cd \u{FDD0}a\u{FDD2}\u{FDD1}b\u{FDD1} x", "cd <a\u{FDD1}b> x"),
        ("an escape ending an unclosed word", "cd \u{FDD0}ab\u{FDD2}", "cd ab"),
        ("an escaped escape and open", "\u{FDD0}\u{FDD2}\u{FDD2}\u{FDD2}\u{FDD0}\u{FDD1}", "<\u{FDD2}\u{FDD0}>"),
        ("an unpaired open", "cd \u{FDD0}my dir then", "cd my dir then"),
        ("a stray close", "cd dir\u{FDD1} now", "cd dir now"),
        ("a stray escape", "cd dir\u{FDD2} now", "cd dir now"),
        ("an unescaped open inside a word", "\u{FDD0}a\u{FDD0}b\u{FDD1}", "a<b>"),
        ("an unpaired open before a later word", "cd \u{FDD0}my dir then \u{FDD0}x\u{FDD1}", "cd my dir then <x>"),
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
