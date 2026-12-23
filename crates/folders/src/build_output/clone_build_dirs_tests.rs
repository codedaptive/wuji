// codechi:test zut
use super::clone_build_dirs;
use std::path::Path;
use system_memory::Memory;
use wuji_api::FileSystem;
use wuji_types::BuildDirClone::{Absent, Copied};

#[test]
fn clones_only_requested_dirs_in_order() {
    let parent = Path::new("parent");
    let folder = Path::new("folder");
    for (dirs, expected, bytes) in [
        (
            vec!["absent".into(), "target".into()],
            vec![Absent { dir: "absent".into() }, Copied { dir: "target".into() }],
            Some(b"output".to_vec()),
        ),
        (vec![], vec![], None),
    ] {
        let fs = Memory::default();
        fs.write_whole(&parent.join("target/a"), b"output").unwrap();
        assert_eq!(clone_build_dirs(&fs, parent, folder, &dirs), expected, "{dirs:?}");
        assert_eq!(fs.read(&folder.join("target/a")).unwrap(), bytes, "{dirs:?}");
    }
}
