// codechi:test zut
//! set_aside_path: the sibling `.<root's name>.wuji-set-aside.<name>` (SPEC-folders WO-folders-8 "Set aside").

use std::path::{Path, PathBuf};

use super::set_aside_path;

#[test]
fn set_aside_path_is_the_roots_hidden_sibling() {
    // (case, root, name, expected)
    let rows = [
        ("a request folder", "/vol/zones/r1", "abc", "/vol/zones/.r1.wuji-set-aside.abc"),
        ("an op id as the name", "/vol/zones/r1", "18f2-3a-0", "/vol/zones/.r1.wuji-set-aside.18f2-3a-0"),
        ("a dotted root", "/vol/zones/req.x", "n", "/vol/zones/.req.x.wuji-set-aside.n"),
        ("a trailing separator", "/vol/zones/r1/", "abc", "/vol/zones/.r1.wuji-set-aside.abc"),
        ("a relative root", "zones/r1", "abc", "zones/.r1.wuji-set-aside.abc"),
    ];
    for (case, root, name, expected) in rows {
        assert_eq!(set_aside_path(Path::new(root), name), PathBuf::from(expected), "{case}");
    }
}
