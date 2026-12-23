// codechi:test zut
use crate::Memory;
use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::TreeSize;

#[test]
fn vanish_after_list() {
    let root = "/real/d";
    let folder = "/real/d/a";
    let file = "/real/d/a/x";
    for (label, mark, walk, skip, bytes, newest) in [
        ("file", file, root, &[][..], 2, Some(30)),
        ("folder before sibling", folder, root, &[], 2, Some(10)),
        ("root", root, root, &[], 0, None),
        ("resolved prefix", file, "/l/d", &[], 2, Some(30)),
        ("skipped top", folder, root, &["a"], 2, Some(10)),
        ("file root retains mark", file, file, &[], 3, Some(50)),
        ("once only", file, root, &[], 2, Some(30)),
    ] {
        let m = Memory::new();
        m.create_dir_all(Path::new(folder)).unwrap();
        m.write_whole(Path::new(file), b"abc").unwrap();
        m.write_whole(Path::new("/real/d/z"), b"ok").unwrap();
        m.make_link(Path::new("/real"), Path::new("/l"));
        for (path, secs) in [(root, 90), (folder, 30), (file, 50), ("/real/d/z", 10)] {
            m.set_mtime(Path::new(path), secs);
        }
        m.vanish_after_list(Path::new(mark));
        let size = m.measure_tree(Path::new(walk), skip).unwrap();
        assert_eq!(size, TreeSize { bytes, newest }, "{label}");
        if !skip.is_empty() || walk == file {
            assert!(m.entry(Path::new(mark)).unwrap().is_some(), "{label}");
            m.measure_tree(Path::new(root), &[]).unwrap();
        }
        assert_eq!(m.entry(Path::new(mark)).unwrap(), None, "{label}");
        assert_eq!(m.entry(Path::new(file)).unwrap(), None, "{label}");
        if label == "once only" {
            m.write_whole(Path::new(file), b"back").unwrap();
            m.set_mtime(Path::new(file), 70);
            let again = m.measure_tree(Path::new(root), &[]).unwrap();
            assert_eq!(again, TreeSize { bytes: 6, newest: Some(70) }, "{label}");
        }
    }
}
