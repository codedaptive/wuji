// codechi:test zut
use super::measure_folder;
use crate::make::FolderError;
use std::io::{self, ErrorKind};
use std::path::Path;
use system_memory::{Memory, Method};
use wuji_api::FileSystem;

#[test]
fn separates_build_bytes_excludes_git_and_names_the_unreadable_folder() {
    let folder = Path::new("folder");
    for (with_target, expected) in [(true, Some((3, 7))), (false, Some((3, 0))), (false, None)] {
        let fs = Memory::default();
        fs.write_whole(&folder.join(".git/x"), b"12345").unwrap();
        fs.write_whole(&folder.join("src/z"), b"123").unwrap();
        if with_target {
            fs.write_whole(&folder.join("target/y"), b"1234567").unwrap();
        }
        if expected.is_none() {
            fs.fail_once(Method::MeasureTree, io::Error::from(ErrorKind::PermissionDenied));
        }
        let result = measure_folder(&fs, folder);
        if let Some(sizes) = expected {
            let measure = result.unwrap();
            assert_eq!((measure.files, measure.build), sizes, "with_target={with_target}");
        } else {
            assert!(matches!(result, Err(FolderError::Io { path, source })
                if path == folder && source.kind() == ErrorKind::PermissionDenied));
        }
    }
}
