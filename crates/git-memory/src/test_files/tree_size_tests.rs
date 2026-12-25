// codechi:test zut
use super::TestFiles;
use std::path::Path;
use wuji_types::TreeSize;

#[test]
fn tree_size() {
    let files = TestFiles::default();
    let mut g = files.lock();
    g.files.insert("root/a".into(), vec![1, 2]);
    g.files.insert("root/out/b".into(), vec![3]);
    g.stamps.insert("root/a".into(), 4);
    g.stamps.insert("root/out/b".into(), 8);
    g.links.insert("root/link".into(), "abc".into());
    g.stamps.insert("root/link".into(), 6);
    g.dirs.insert("root".into());
    g.stamps.insert("root".into(), 20);
    g.dirs.insert("root/out".into());
    g.stamps.insert("root/out".into(), 9);
    g.dirs.insert("root/late".into());
    g.stamps.insert("root/late".into(), 7);
    for (skip, bytes, newest) in [
        (vec![], 6, Some(9)),
        (vec!["out"], 5, Some(7)),
        (vec!["out", "late"], 5, Some(6)),
        (vec!["out", "a", "late"], 3, Some(6)),
    ] {
        assert_eq!(g.tree_size(Path::new("root"), &skip), TreeSize { bytes, newest }, "{skip:?}");
    }
}
