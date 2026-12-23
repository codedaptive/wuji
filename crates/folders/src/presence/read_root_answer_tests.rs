// codechi:test zut
use std::io;
use std::path::Path;
use system_memory::{Memory, Method};
use wuji_api::FileSystem;

use super::{read_root_answer, RootAnswer, WalkAnswer};

#[test]
fn read_root_answer_distinguishes_entries_missing_roots_and_errors() {
    use RootAnswer::{Failed, Folder, NotFolder, NotFound};
    for (root, failure, expected) in [
        ("folder", None, Folder),
        ("file", None, NotFolder),
        ("link", None, NotFolder),
        ("folder/missing", None, NotFound(WalkAnswer::Ancestor { path: "folder".into(), volume: 17 })),
        ("blocked", Some(Method::Entry), Failed("denied".into())),
    ] {
        let fs = Memory::new();
        fs.create_dir_all(Path::new("folder")).unwrap();
        fs.set_volume(Path::new("folder"), 17);
        fs.write_whole(Path::new("file"), b"data").unwrap();
        fs.make_link(Path::new("folder"), Path::new("link"));
        if let Some(method) = failure {
            fs.fail_once(method, io::Error::other("denied"));
        }
        assert_eq!(read_root_answer(&fs, Path::new(root)), expected, "{root}");
    }
}
