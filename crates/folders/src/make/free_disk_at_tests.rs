// codechi:test zut
use super::{free_disk_at, FolderError};
use std::{io, path::Path};
use system_memory::{Memory, Method};
use wuji_api::FileSystem;

#[test]
fn free_disk_at_probes_the_nearest_existing_entry() {
    let fs = Memory::new();
    fs.create_dir_all(Path::new("repo/work")).unwrap();
    fs.set_volume(Path::new("repo"), 1);
    fs.set_volume(Path::new("repo/work"), 2);
    fs.set_free_bytes(1, 100);
    fs.set_free_bytes(2, 300);
    for (path, expected) in [("repo", 100), ("repo/work", 300), ("repo/work/new/deep", 300)] {
        assert_eq!(free_disk_at(&fs, Path::new(path)).unwrap(), expected, "{path}");
    }

    fs.fail_once(Method::FreeBytes, io::Error::from_raw_os_error(13));
    let error = free_disk_at(&fs, Path::new("repo/work/new/deep")).unwrap_err();
    let FolderError::DiskProbe { path, reason } = error else { panic!("{error:?}") };
    assert_eq!(path, Path::new("repo/work"));
    assert_eq!(reason, format!("statvfs on repo/work: {}", io::Error::from_raw_os_error(13)));
}
