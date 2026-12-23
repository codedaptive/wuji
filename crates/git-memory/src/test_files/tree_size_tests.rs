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
    for (skip, bytes, newest) in [
        (vec![], 6, Some(8)),
        (vec!["out"], 5, Some(6)),
        (vec!["out", "a"], 3, Some(6)),
    ] {
        assert_eq!(g.tree_size(Path::new("root"), &skip), TreeSize { bytes, newest }, "{skip:?}");
    }
}
