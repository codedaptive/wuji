// codechi:test zut
//! set_aside_file: `<common>/wuji/set-aside/<name>` (SPEC-folders WO-folders-8 "Set aside").

use std::path::{Path, PathBuf};

use super::set_aside_file;

#[test]
fn set_aside_file_is_under_wuji_set_aside() {
    // (case, common, name, expected)
    let rows = [
        ("a repository's common dir", "/repo/.git", "abc", "/repo/.git/wuji/set-aside/abc"),
        ("an op id as the name", "/srv/r.git", "18f2-3a-0", "/srv/r.git/wuji/set-aside/18f2-3a-0"),
    ];
    for (case, common, name, expected) in rows {
        assert_eq!(set_aside_file(Path::new(common), name), PathBuf::from(expected), "{case}");
    }
}
