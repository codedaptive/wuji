// codechi:test zut
use std::path::Path;

use super::not_a_folder;
use wuji_types::FolderError;

#[test]
fn not_a_folder_preserves_path_and_reason() {
    for (input, message, expected_path, expected_reason) in [
        ("zone/request", "no record", "zone/request", "no record"),
        ("../other zone", " no branch ", "../other zone", " no branch "),
    ] {
        let FolderError::NotAFolder { path, reason } = not_a_folder(Path::new(input), message) else {
            panic!("expected NotAFolder for {input}");
        };
        assert_eq!(path, Path::new(expected_path));
        assert_eq!(reason, expected_reason);
    }
}
