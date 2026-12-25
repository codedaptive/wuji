// codechi:test zut
use crate::read_marked_files;
use wuji_types::JoinRunError;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use system_memory::Memory;
use wuji_api::FileSystem;

#[test]
fn a_link_to_a_directory_reports_a_file_read_error() {
    let fs = Memory::new();
    fs.create_dir_all(Path::new("repo/dir")).unwrap();
    fs.make_link(Path::new("dir"), Path::new("repo/link"));
    let error = read_marked_files(&fs, Path::new("repo"), &[PathBuf::from("link")]).unwrap_err();
    match error {
        JoinRunError::FileRead { path, source } => {
            assert_eq!(path, PathBuf::from("repo/link"));
            assert_eq!(source.kind(), ErrorKind::IsADirectory);
        }
        other => panic!("expected FileRead, got {other:?}"),
    }
}
