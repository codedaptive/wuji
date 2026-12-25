use super::bare_word;

#[test]
fn bare_word_accepts_only_nonempty_safe_ascii() {
    for (word, expected) in [
        ("", false),
        ("Zone2", true),
        ("-", true),
        ("_", true),
        (".", true),
        ("/", true),
        (",", true),
        (":", true),
        ("@", true),
        ("=", true),
        ("+", true),
        ("%", true),
        ("a b", false),
        ("it's", false),
        (r"a\b", false),
        ("café", false),
    ] {
        assert_eq!(bare_word(word), expected, "{word:?}");
    }
}
