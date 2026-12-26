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
        assert_eq!(g.tree_size(Path::new("root"), &skip).unwrap(), TreeSize { bytes, newest }, "{skip:?}");
    }
}

type Row = (&'static str, &'static str, &'static str, &'static [&'static str], Option<&'static str>);

#[test]
fn tree_size_with_unreadable_folder() {
    let rows: [Row; 5] = [
        ("included child", "root/out", "root", &[], Some("root/out: ")),
        ("skipped child", "root/out", "root", &["out"], None),
        ("measured child", "root/out", "root/out", &[], Some("root/out: ")),
        ("measured root", "root", "root", &[], Some("root: ")),
        ("beneath the mark", "root", "root/out", &[], Some("root/out: ")),
    ];
    let mut failures = Vec::new();
    for (name, unreadable, path, skip, expected_prefix) in rows {
        if std::panic::catch_unwind(|| {
            let files = TestFiles::default();
            let mut g = files.lock();
            g.dirs.insert("root".into());
            g.dirs.insert("root/out".into());
            g.files.insert("root/a".into(), vec![1, 2]);
            g.files.insert("root/out/b".into(), vec![3]);
            g.unreadable.insert(unreadable.into());
            let result = g.tree_size(Path::new(path), skip);
            if let Some(prefix) = expected_prefix {
                let error = result.unwrap_err();
                assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied, "{name}");
                assert!(error.to_string().starts_with(prefix), "{name}: {error}");
            } else {
                assert_eq!(result.unwrap(), TreeSize { bytes: 2, newest: None }, "{name}");
            }
        }).is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
