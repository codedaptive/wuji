// codechi:test zut
use crate::test_files::TestFiles;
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
