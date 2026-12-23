// codechi:test zut
use crate::Memory;
use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::TreeSize;

#[test]
fn measure_tree_top_level_only() {
    let m = Memory::new();
    m.write_whole(Path::new("/dir/sub/skip/a"), b"abc").unwrap();
    m.write_whole(Path::new("/dir/skip/b"), b"omit").unwrap();
    m.make_link(Path::new("sub"), Path::new("/dir/link"));
    m.create_dir_all(Path::new("/empty")).unwrap();
    for (path, secs) in [
        ("/dir", 90), ("/dir/skip", 80), ("/dir/skip/b", 70), ("/dir/sub", 60),
        ("/dir/sub/skip/a", 40), ("/dir/sub/skip", 30), ("/empty", 20),
    ] {
        m.set_mtime(Path::new(path), secs);
    }
    m.set_link_mtime(Path::new("/dir/link"), 50);
    for (label, path, bytes, newest) in [
        ("nested skip counts, top skip and root excluded", "/dir", 6, Some(60)),
        ("link itself", "/dir/link", 3, Some(50)),
        ("file itself", "/dir/sub/skip/a", 3, Some(40)),
        ("parent link followed", "/dir/link/skip/a", 3, Some(40)),
        ("only skipped entries", "/dir/sub", 0, None),
        ("empty folder", "/empty", 0, None),
        ("missing", "/absent", 0, None),
    ] {
        assert_eq!(m.measure_tree(Path::new(path), &["skip"]).unwrap(), TreeSize { bytes, newest }, "{label}");
    }
}
