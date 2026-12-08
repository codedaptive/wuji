//! resolution_path: store entry paths written out by hand.

use crate::resolution_path::resolution_path;
use std::path::{Path, PathBuf};

#[test]
fn puts_the_entry_under_wuji_resolutions() {
    let rows = [
        ("/repo/.git", "a-b-c", "/repo/.git/wuji/resolutions/a-b-c"),
        ("relative/.git", "a-b-c", "relative/.git/wuji/resolutions/a-b-c"),
        ("/repo/.git", "x.1.tmp", "/repo/.git/wuji/resolutions/x.1.tmp"),
    ];
    for (common_dir, name, expected) in rows {
        assert_eq!(resolution_path(Path::new(common_dir), name), PathBuf::from(expected), "{common_dir} {name}");
    }
}
