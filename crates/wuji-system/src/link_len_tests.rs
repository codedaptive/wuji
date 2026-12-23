// codechi:test zut
use super::link_len::link_len;
use std::path::Path;

#[test]
fn link_len_is_the_target_text_length() {
    for (name, target, expected) in [
        ("a bare name", "file", 4),
        ("nothing", "", 0),
        ("a relative path", "sub/file.txt", 12),
        ("a non-ASCII name", "é", 2),
    ] {
        assert_eq!(link_len(Path::new(target)), expected, "{name}");
    }
}
