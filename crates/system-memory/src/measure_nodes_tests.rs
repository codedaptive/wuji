// codechi:test zut
use crate::{Memory, Method};
use std::{io::{self, ErrorKind}, path::Path};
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

#[test]
fn measure_tree_names_failed_entries_and_preserves_skips_and_vanishes() {
    let kind = ErrorKind::PermissionDenied;
    let mut failures = Vec::new();
    for (label, walk, marked, expected, skip, vanish, whole_call) in [
        ("folder root", "/real/d", "/real/d", Some("/real/d"), false, false, false),
        ("file root", "/real/d/a/x", "/real/d/a/x", Some("/real/d/a/x"), false, false, false),
        ("file below", "/real/d", "/real/d/a/x", Some("/real/d/a/x"), false, false, false),
        ("folder below", "/real/d", "/real/d/a", Some("/real/d/a"), false, false, false),
        ("parent link", "/l/d", "/real/d/a/x", Some("/l/d/a/x"), false, false, false),
        ("skipped subtree", "/real/d", "/real/d/a/x", None, true, false, false),
        ("vanished subtree", "/real/d", "/real/d/a/x", None, false, true, false),
        ("error preserves vanish", "/real/d", "/real/d/z", Some("/real/d/z"), false, true, false),
        ("whole call error", "/real/d", "", Some(""), false, false, true),
    ] {
        let m = Memory::new();
        m.write_whole(Path::new("/real/d/a/x"), b"abc").unwrap();
        m.write_whole(Path::new("/real/d/z"), b"ok").unwrap();
        m.make_link(Path::new("/real"), Path::new("/l"));
        for (path, secs) in [("/real/d/a", 30), ("/real/d/a/x", 50), ("/real/d/z", 10)] {
            m.set_mtime(Path::new(path), secs);
        }
        if vanish {
            m.vanish_after_list(Path::new("/real/d/a"));
        }
        if whole_call {
            m.fail_once(Method::MeasureTree, io::Error::from(kind));
        } else {
            m.fail_entry_at(marked, kind);
        }
        let skip_names: &[&str] = if skip { &["a"] } else { &[] };
        let actual = m.measure_tree(Path::new(walk), skip_names);
        match expected {
            Some(path) => {
                let text = if whole_call {
                    io::Error::from(kind).to_string()
                } else {
                    format!("{}: {}", Path::new(path).display(), io::Error::from(kind))
                };
                if !matches!(&actual, Err(error) if error.kind() == kind && error.to_string() == text) {
                    failures.push(format!("{label}: expected {kind:?} {text:?}, got {actual:?}"));
                }
            }
            None => {
                if !matches!(&actual, Ok(size) if *size == (TreeSize { bytes: 2, newest: Some(10) })) {
                    failures.push(format!("{label}: expected 2 bytes and newest 10, got {actual:?}"));
                }
            }
        }
        if label == "error preserves vanish" && !matches!(m.entry(Path::new("/real/d/a")), Ok(Some(_))) {
            failures.push(format!("{label}: vanished entry was consumed by failed walk"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
