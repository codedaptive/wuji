// codechi:test zut
use super::partly_removed::partly_removed;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use system_memory::{Memory, Method};
use wuji_api::FileSystem;
use wuji_types::FolderError;

#[test]
fn partly_removed_names_the_path_and_its_entries_sorted() {
    for (folder, unlistable, expected) in [
        ("/wt/held", false, vec![".git", "Cargo.toml", "README", "kit"]),
        ("/wt/missing", false, vec![]),
        ("/wt/held", true, vec![]),
    ] {
        let fs = Memory::new();
        for name in ["kit/zone/file", "README", ".git", "Cargo.toml"] {
            fs.write_whole(&Path::new("/wt/held").join(name), b"x").unwrap();
        }
        if unlistable {
            fs.fail_once(Method::List, ErrorKind::PermissionDenied.into());
        }
        let FolderError::PartlyRemoved { path, left } = partly_removed(&fs, Path::new(folder)) else {
            panic!("expected PartlyRemoved for {folder}")
        };
        assert_eq!(path, PathBuf::from(folder));
        assert_eq!(left, expected.into_iter().map(PathBuf::from).collect::<Vec<_>>(), "{folder} unlistable={unlistable}");
    }
}
