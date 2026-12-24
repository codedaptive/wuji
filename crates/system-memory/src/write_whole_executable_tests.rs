// codechi:test zut
use crate::{Memory, Node};
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn write_whole_executable_sets_the_mark_and_keeps_time() {
    for (name, overwrite, time) in [("new", false, 0), ("overwrite", true, 42)] {
        let m = Memory::new();
        let path = Path::new("/file");
        if overwrite {
            m.write_whole(path, b"old").unwrap();
            m.set_mtime(path, 42);
        }
        m.write_whole_executable(path, b"new").unwrap();
        assert_eq!(m.tree()[path], Node::File(b"new".to_vec(), time, 1), "{name}");
        assert!(m.runnable(path), "{name}");
    }
}
