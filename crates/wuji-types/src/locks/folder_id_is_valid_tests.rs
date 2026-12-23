// codechi:test zut

use super::folder_id_is_valid;

#[test]
fn folder_id_is_valid_accepts_and_refuses() {
    for id in ["a", ".x", "a".repeat(100).as_str(), "a b~"] {
        assert!(folder_id_is_valid(id), "folder {id:?}");
    }
    for id in [
        "", "a".repeat(101).as_str(), "a/b", "a\\b", "a\0b", "a\nb", "a\tb", "a\x7fb", "é",
        "a\u{85}b", ".", "..",
    ] {
        assert!(!folder_id_is_valid(id), "folder {id:?}");
    }
}
