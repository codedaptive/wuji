// codechi:test zut
use crate::test_files::TestFiles;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use wuji_api::{contract::FileSystemOwner, FileSystem};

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
    let files = TestFiles::default();
    let (folder, inner) = (Path::new("root/d"), Path::new("root/d/inner"));
    files.create_dir_all(inner).unwrap();
    files.set_unreadable(folder);
    files.set_unreadable(inner);
    assert_eq!(files.measure_tree(folder, &[]).unwrap_err().kind(), ErrorKind::PermissionDenied);
    assert!(files.remove_tree(folder).unwrap());
    files.create_dir_all(inner).unwrap();
    assert!(files.measure_tree(folder, &[]).is_ok());
}
