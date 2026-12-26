// codechi:test zut

use super::kept_attempt_line;

#[test]
fn kept_attempt_line_cases() {
    for (k, old, new, finished, expected) in [
        (2, "abc", "def", true, "attempt 2 was kept before: the request branch had moved from abc to def"),
        (3, "123", "456", false, "kept attempt 3: the request branch moved from 123 to 456; the attempt folders are removed"),
    ] {
        assert_eq!(kept_attempt_line(k, old, new, finished), expected, "finished={finished}");
    }
}
