// codechi:test zut
use crate::{Memory, Method};
use std::{io::{self, ErrorKind}, path::{Path, PathBuf}};
use wuji_api::FileSystem;
use wuji_types::TreeSize;

#[test]
fn measure_tree_refuses_a_path_beneath_a_marked_folder() {
    let m = Memory::new();
    m.write_whole(Path::new("/m/x/a"), b"file").unwrap();
    m.make_link(Path::new("/m"), Path::new("/l"));
    m.refuse_listing("/m");
    let mut failed = Vec::new();
    for (path, expected) in [
        ("/m/x", "/m/x: Permission denied (os error 13)"),
        ("/l/x", "/l/x: Permission denied (os error 13)"),
    ] {
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let error = m.measure_tree(Path::new(path), &[]).unwrap_err();
            assert_eq!(error.kind(), ErrorKind::PermissionDenied, "{path}");
            assert_eq!(error.to_string(), expected, "{path}");
        })).is_err() { failed.push(path); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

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
    let (denied, missing) = (ErrorKind::PermissionDenied, ErrorKind::NotFound);
    let mut failures = Vec::new();
    for (label, walk, marked, kind, expected, skip, vanish, whole_call) in [
        ("folder root", "/real/d", "/real/d", denied, Err("/real/d"), false, false, false),
        ("file root", "/real/d/a/x", "/real/d/a/x", denied, Err("/real/d/a/x"), false, false, false),
        ("file below", "/real/d", "/real/d/a/x", denied, Err("/real/d/a/x"), false, false, false),
        ("parent link", "/l/d", "/real/d/a/x", denied, Err("/l/d/a/x"), false, false, false),
        ("skipped subtree", "/real/d", "/real/d/a/x", denied, Ok((2, Some(10))), true, false, false),
        ("vanished subtree", "/real/d", "/real/d/a/x", denied, Ok((2, Some(10))), false, true, false),
        ("error preserves vanish", "/real/d", "/real/d/z", denied, Err("/real/d/z"), false, true, false),
        ("whole call error", "/real/d", "", denied, Err(""), false, false, true),
        ("not found file below", "/real/d", "/real/d/a/x", missing, Ok((2, Some(30))), false, false, false),
        ("not found folder below", "/real/d", "/real/d/a", missing, Ok((2, Some(10))), false, false, false),
        ("not found folder root", "/real/d", "/real/d", missing, Ok((0, None)), false, false, false),
        ("not found resolved root", "/l/d", "/real/d", missing, Ok((0, None)), false, false, false),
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
        let before = m.tree();
        let skip_names: &[&str] = if skip { &["a"] } else { &[] };
        let actual = m.measure_tree(Path::new(walk), skip_names);
        match expected {
            Err(path) => {
                let text = if whole_call {
                    io::Error::from(kind).to_string()
                } else {
                    let shown = match path.strip_prefix(walk).and_then(|tail| tail.strip_prefix('/')) {
                        Some(tail) => Path::new(walk).join(tail),
                        None => PathBuf::from(path),
                    };
                    format!("{}: {}", shown.display(), io::Error::from(kind))
                };
                if !matches!(&actual, Err(error) if error.kind() == kind && error.to_string() == text) {
                    failures.push(format!("{label}: expected {kind:?} {text:?}, got {actual:?}"));
                }
            }
            Ok((bytes, newest)) => {
                if !matches!(&actual, Ok(size) if *size == (TreeSize { bytes, newest })) {
                    failures.push(format!("{label}: expected {bytes} bytes and newest {newest:?}, got {actual:?}"));
                }
            }
        }
        if !vanish && m.tree() != before {
            failures.push(format!("{label}: the walk changed the tree"));
        }
        if vanish && expected.is_err() && !m.lock().vanish_after_list.contains(Path::new("/real/d/a")) {
            failures.push(format!("{label}: the failed walk consumed the vanish_after_list mark"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn measure_tree_drops_the_mark_of_a_vanished_folder() {
    let mut failed = Vec::new();
    for (row, marked) in [("vanished folder", "/real/d/a"), ("folder below vanished", "/real/d/a/inner")] {
        if std::panic::catch_unwind(|| {
            let m = Memory::new();
            m.write_whole(Path::new("/real/d/a/x"), b"file").unwrap();
            m.create_dir_all(Path::new(marked)).unwrap();
            m.refuse_listing(marked);
            m.vanish_after_list(Path::new("/real/d/a"));
            assert!(m.measure_tree(Path::new("/real/d"), &[]).is_ok(), "{row}");
            m.create_dir_all(Path::new(marked)).unwrap();
            assert_eq!(m.list(Path::new(marked)).map_err(|e| e.kind()), Ok(Some(vec![])), "{row}");
        }).is_err() {
            failed.push(row);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
