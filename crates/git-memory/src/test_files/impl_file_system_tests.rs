// codechi:test zut
use crate::test_files::TestFiles;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use wuji_api::{contract::FileSystemOwner, FileSystem};
use wuji_types::FsEntryKind;

struct Owner {
    files: TestFiles,
    root: PathBuf,
}

impl FileSystemOwner for Owner {
    fn file_system(&self) -> &dyn FileSystem {
        &self.files
    }

    fn root(&self) -> &Path {
        &self.root
    }

    fn make_link(&self, target: &Path, link: &Path) {
        self.files.make_link(target, link);
    }

    fn clones(&self) -> bool {
        true
    }

    fn set_mtime(&self, path: &Path, secs: u64) {
        self.files.set_mtime(path, secs);
    }

    fn make_unreadable(&self, path: &Path) -> bool {
        self.files.set_unreadable(path);
        true
    }
}

fn owner() -> Owner {
    let files = TestFiles::default();
    let root = PathBuf::from(if cfg!(windows) { r"C:\files" } else { "/files" });
    files.create_dir_all(&root).unwrap();
    Owner { files, root }
}

wuji_api::contract_cases!(file_system, owner);

#[test]
fn remove_tree() {
    let (folder, inner, file) = (Path::new("root/d"), Path::new("root/d/inner"), Path::new("root/d/inner/f"));
    let rows = [
        ("folder marked", Some(folder), Err(ErrorKind::PermissionDenied)),
        ("inner folder marked", Some(inner), Err(ErrorKind::PermissionDenied)),
        ("nothing marked", None, Ok(true)),
    ];
    let mut failures = Vec::new();
    for (name, marked, expected) in rows {
        if std::panic::catch_unwind(|| {
            let files = TestFiles::default();
            files.create_dir_all(inner).unwrap();
            files.write_whole(file, b"x").unwrap();
            if let Some(path) = marked {
                files.set_unreadable(path);
            }
            assert_eq!(files.remove_tree(folder).map_err(|error| error.kind()), expected, "{name}");
            if expected.is_err() {
                assert_eq!(files.entry(file).map_err(|e| e.kind()), Err(ErrorKind::PermissionDenied), "{name}");
                assert_eq!(files.entry(folder).unwrap().unwrap().kind, FsEntryKind::Folder, "{name}");
                let error = files.measure_tree(folder, &[]).unwrap_err();
                assert_eq!(error.kind(), ErrorKind::PermissionDenied, "{name}");
            } else {
                assert!(files.entry(folder).unwrap().is_none(), "{name}");
                files.create_dir_all(inner).unwrap();
                assert!(files.measure_tree(folder, &[]).is_ok(), "{name}");
            }
        }).is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}
