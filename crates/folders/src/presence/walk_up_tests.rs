// codechi:test zut
use std::io;
use std::path::Path;
use system_memory::{Memory, Method};
use wuji_api::FileSystem;

use super::{walk_up, WalkAnswer};

#[test]
fn walk_up_stops_at_the_nearest_answer_or_error() {
    use WalkAnswer::{Ancestor, Failed, NoAncestor};
    for (root, failure, expected) in [
        ("base/mount/missing/root", None, Ancestor { path: "base/mount".into(), volume: 23 }),
        ("base/blocked/root", Some(Method::Entry), Failed { path: "base/blocked".into(), why: "denied".into() }),
        ("base/mount/root", Some(Method::VolumeOf), Failed { path: "base/mount".into(), why: "denied".into() }),
        ("absent/parent/root", None, NoAncestor),
    ] {
        let fs = Memory::new();
        fs.create_dir_all(Path::new("base/mount")).unwrap();
        fs.set_volume(Path::new("base/mount"), 23);
        if let Some(method) = failure {
            fs.fail_once(method, io::Error::other("denied"));
        }
        assert_eq!(walk_up(&fs, Path::new(root)), expected, "{root}");
    }
}
