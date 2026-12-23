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
}

fn owner() -> Owner {
    let files = TestFiles::default();
    let root = PathBuf::from(if cfg!(windows) { r"C:\files" } else { "/files" });
    files.create_dir_all(&root).unwrap();
    Owner { files, root }
}

wuji_api::contract_cases!(file_system, owner);

#[test]
fn test_files_filesystem_contract_rows() {
    use std::io::ErrorKind;
    use wuji_types::FsEntryKind;

    let rows: [(&str, fn()); 3] = [
        ("append through link", || {
            let files = TestFiles::default();
            let target = Path::new("/files/target");
            let link = Path::new("/files/link");
            files.create_dir_all(Path::new("/files")).unwrap();
            files.write_whole(target, b"first\n").unwrap();
            files.make_link(target, link);
            files.append_line(link, b"second").unwrap();
            assert_eq!(files.read(target).unwrap(), Some(b"first\nsecond\n".to_vec()), "append through link");
            assert_eq!(files.entry(link).unwrap().map(|entry| entry.kind), Some(FsEntryKind::Link), "append through link");
        }),
        ("rename moves folder contents", || {
            let files = TestFiles::default();
            let old = Path::new("/files/old");
            let new = Path::new("/files/new");
            files.create_dir_all(old).unwrap();
            files.write_whole(&old.join("file"), b"data").unwrap();
            let result = files.rename(old, new);
            assert!(result.is_ok(), "rename moves folder contents: {result:?}");
            assert_eq!(files.read(&new.join("file")).unwrap(), Some(b"data".to_vec()), "rename moves folder contents");
            assert_eq!(files.read(&old.join("file")).unwrap(), None, "rename moves folder contents");
        }),
        ("free bytes rejects nul", || {
            let files = TestFiles::default();
            let result = files.free_bytes(Path::new("/files/invalid\0path"));
            assert_eq!(result.as_ref().err().map(|error| error.kind()), Some(ErrorKind::InvalidInput), "free bytes rejects nul");
        }),
    ];
    let mut failures = Vec::new();
    for (name, row) in rows {
        if std::panic::catch_unwind(row).is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
