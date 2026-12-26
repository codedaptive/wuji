// codechi:test zut
use crate::Memory;
use std::io::ErrorKind;
use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::FsEntryKind;

#[test]
fn refuse_listing() {
    let m = Memory::new();
    m.create_dir_all(Path::new("/a")).unwrap();
    m.write_whole(Path::new("/b/file"), b"sibling").unwrap();
    m.refuse_listing("/a");

    for row in ["entry", "list", "measure_tree", "sibling list"] {
        match row {
            "entry" => assert_eq!(
                m.entry(Path::new("/a")).unwrap().map(|facts| facts.kind),
                Some(FsEntryKind::Folder),
                "{row}"
            ),
            "list" => assert_eq!(
                m.list(Path::new("/a")).unwrap_err().kind(),
                ErrorKind::PermissionDenied,
                "{row}"
            ),
            "measure_tree" => {
                let error = m.measure_tree(Path::new("/a"), &[]).unwrap_err();
                assert_eq!(error.kind(), ErrorKind::PermissionDenied, "{row}");
                assert!(error.to_string().starts_with("/a: "), "{row}: {error}");
            }
            "sibling list" => assert_eq!(m.list(Path::new("/b")).unwrap().unwrap(), ["file"], "{row}"),
            _ => unreachable!(),
        }
    }
}
