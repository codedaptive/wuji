// codechi:test zut
use super::folder_answered_tree;
use git_memory::GitMemory;
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use system_memory::Memory;
use wuji_api::{FileSystem, GitObjects};
use wuji_types::{BuildDirClone, EntryFacts, GitError, Oid, TreeEntryKind, TreeSize, ZoneResolveError};

#[derive(Clone, Copy)]
enum InFolder {
    Gone,
    File(&'static [u8]),
    Executable(&'static [u8]),
    Link(&'static [u8]),
    Folder,
}

type Entry = Option<(TreeEntryKind, &'static [u8])>;

fn tree_of(git: &GitMemory, entry: Entry) -> Oid {
    let mut entries = vec![("other.txt".to_string(), TreeEntryKind::File, git.write_blob(b"other\n").unwrap())];
    entries.extend(entry.map(|(kind, bytes)| ("a.txt".to_string(), kind, git.write_blob(bytes).unwrap())));
    git.tree_of_entries(&entries).unwrap()
}

fn put(fs: &Memory, path: &Path, held: InFolder) {
    match held {
        InFolder::Gone => Ok(()),
        InFolder::File(bytes) => fs.write_whole(path, bytes),
        InFolder::Executable(bytes) => fs.write_whole_executable(path, bytes),
        InFolder::Link(target) => fs.write_link(path, target),
        InFolder::Folder => fs.create_dir_all(path),
    }
    .unwrap();
}

#[test]
fn answers_each_file_from_the_folder() {
    use TreeEntryKind::{ExecutableFile, File, Link};
    let link_refused = "a.txt: the folder holds a link the caller's tree does not hold";
    let rows: [(&str, Entry, InFolder, Result<Entry, &str>); 12] = [
        ("equal bytes keep the tree", Some((File, b"same\n")), InFolder::File(b"same\n"), Ok(Some((File, b"same\n")))),
        ("different bytes take the folder's", Some((File, b"tree\n")), InFolder::File(b"folder\n"), Ok(Some((File, b"folder\n")))),
        (
            "an executable entry keeps its kind",
            Some((ExecutableFile, b"tree\n")),
            InFolder::Executable(b"folder\n"),
            Ok(Some((ExecutableFile, b"folder\n"))),
        ),
        ("a path the folder lacks is removed", Some((File, b"tree\n")), InFolder::Gone, Ok(None)),
        ("a path the tree lacks is added", None, InFolder::File(b"folder\n"), Ok(Some((File, b"folder\n")))),
        ("a folder is skipped", Some((File, b"tree\n")), InFolder::Folder, Ok(Some((File, b"tree\n")))),
        ("a link with the tree's target is kept", Some((Link, b"target")), InFolder::Link(b"target"), Ok(Some((Link, b"target")))),
        ("a link with another target is refused", Some((Link, b"target")), InFolder::Link(b"elsewhere"), Err("a.txt: the caller's tree holds this link with another target")),
        ("a link with a slashed target is kept", Some((Link, b"dir/target")), InFolder::Link(b"dir/target"), Ok(Some((Link, b"dir/target")))),
        ("a link with another slashed target is refused", Some((Link, b"dir/target")), InFolder::Link(b"dir/other"), Err("a.txt: the caller's tree holds this link with another target")),
        ("a link the tree lacks is refused", None, InFolder::Link(b"target"), Err(link_refused)),
        ("an executable the tree lacks is added as a file", None, InFolder::Executable(b"folder\n"), Ok(Some((File, b"folder\n")))),
    ];
    let mut failed = Vec::new();
    for (name, in_tree, in_folder, expected) in rows {
        let (git, fs) = (GitMemory::new("/repo"), Memory::new());
        fs.create_dir_all(Path::new("/repo")).unwrap();
        put(&fs, Path::new("/repo/a.txt"), in_folder);
        let tree = tree_of(&git, in_tree);
        let actual = folder_answered_tree(&git, &fs, Path::new("/repo"), &tree, &[PathBuf::from("a.txt")]);
        let holds = match (&actual, expected) {
            (Ok(answered), Ok(entry)) => *answered == tree_of(&git, entry),
            (Err(ZoneResolveError::Git(error)), Err(text)) => *error == GitError::refusal(Vec::new(), text),
            _ => false,
        };
        if !holds {
            failed.push(format!("{name}: {actual:?}"));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

#[cfg(windows)]
#[test]
fn keeps_a_link_read_back_with_backslashes() {
    let (git, fs) = (GitMemory::new("/repo"), Memory::new());
    fs.create_dir_all(Path::new("/repo")).unwrap();
    put(&fs, Path::new("/repo/a.txt"), InFolder::Link(b"dir\\target"));
    let tree = tree_of(&git, Some((TreeEntryKind::Link, b"dir/target")));
    let actual = folder_answered_tree(&git, &fs, Path::new("/repo"), &tree, &[PathBuf::from("a.txt")]);
    let expected = tree_of(&git, Some((TreeEntryKind::Link, b"dir/target")));
    assert!(matches!(&actual, Ok(answered) if *answered == expected), "{actual:?}");
}

#[cfg(windows)]
#[test]
fn refuses_a_link_whose_blob_holds_backslashes() {
    let (git, fs) = (GitMemory::new("/repo"), Memory::new());
    fs.create_dir_all(Path::new("/repo")).unwrap();
    put(&fs, Path::new("/repo/a.txt"), InFolder::Link(b"dir\\target"));
    let tree = tree_of(&git, Some((TreeEntryKind::Link, b"dir\\target")));
    let actual = folder_answered_tree(&git, &fs, Path::new("/repo"), &tree, &[PathBuf::from("a.txt")]);
    let expected = GitError::refusal(Vec::new(), "a.txt: the caller's tree holds this link with another target");
    assert!(matches!(&actual, Err(ZoneResolveError::Git(error)) if *error == expected), "{actual:?}");
}

#[cfg(unix)]
#[test]
fn keeps_a_link_whose_non_utf8_target_equals_its_blob() {
    let (git, fs) = (GitMemory::new("/repo"), Memory::new());
    fs.create_dir_all(Path::new("/repo")).unwrap();
    put(&fs, Path::new("/repo/a.txt"), InFolder::Link(b"dir/\xfftarget"));
    let tree = tree_of(&git, Some((TreeEntryKind::Link, b"dir/\xfftarget")));
    let actual = folder_answered_tree(&git, &fs, Path::new("/repo"), &tree, &[PathBuf::from("a.txt")]);
    let expected = tree_of(&git, Some((TreeEntryKind::Link, b"dir/\xfftarget")));
    assert!(matches!(&actual, Ok(answered) if *answered == expected), "{actual:?}");
}

#[test]
fn answers_a_file_gone_before_its_read_as_absent() {
    let rows: [(&str, Entry); 2] = [
        ("a held file is removed", Some((TreeEntryKind::File, b"tree\n"))),
        ("an unheld file stays absent", None),
    ];
    let mut failed = Vec::new();
    for (name, in_tree) in rows {
        let git = GitMemory::new("/repo");
        let memory = Memory::new();
        memory.create_dir_all(Path::new("/repo")).unwrap();
        memory.write_whole(Path::new("/repo/a.txt"), b"folder\n").unwrap();
        let fs = VanishingFile(memory);
        let tree = tree_of(&git, in_tree);
        let actual = folder_answered_tree(&git, &fs, Path::new("/repo"), &tree, &[PathBuf::from("a.txt")]);
        if !matches!(&actual, Ok(answered) if *answered == tree_of(&git, None)) {
            failed.push(format!("{name}: {actual:?}"));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

struct VanishingFile(Memory);

impl FileSystem for VanishingFile {
    fn read(&self, _path: &Path) -> io::Result<Option<Vec<u8>>> { Ok(None) }
    fn write_whole(&self, _path: &Path, _bytes: &[u8]) -> io::Result<()> { unreachable!() }
    fn append_line(&self, _path: &Path, _bytes: &[u8]) -> io::Result<()> { unreachable!() }
    fn remove_file(&self, _path: &Path) -> io::Result<bool> { unreachable!() }
    fn rename(&self, _from: &Path, _to: &Path) -> io::Result<()> { unreachable!() }
    fn create_dir_all(&self, _path: &Path) -> io::Result<()> { unreachable!() }
    fn list(&self, _dir: &Path) -> io::Result<Option<Vec<OsString>>> { unreachable!() }
    fn entry(&self, path: &Path) -> io::Result<Option<EntryFacts>> { self.0.entry(path) }
    fn remove_tree(&self, _path: &Path) -> io::Result<bool> { unreachable!() }
    fn clone_tree(&self, _parent: &Path, _folder: &Path, _dir: &str) -> BuildDirClone { unreachable!() }
    fn measure_tree(&self, _path: &Path, _skip: &[&str]) -> io::Result<TreeSize> { unreachable!() }
    fn free_bytes(&self, _path: &Path) -> io::Result<u64> { unreachable!() }
    fn volume_of(&self, _path: &Path) -> io::Result<u64> { unreachable!() }
    fn realpath_forgiving(&self, _path: &Path) -> PathBuf { unreachable!() }
    fn write_whole_executable(&self, _path: &Path, _bytes: &[u8]) -> io::Result<()> { unreachable!() }
    fn write_link(&self, _path: &Path, _target: &[u8]) -> io::Result<()> { unreachable!() }
    fn runnable(&self, _path: &Path) -> bool { unreachable!() }
    fn write_new(&self, _path: &Path, _bytes: &[u8], _mode: Option<u32>) -> io::Result<()> { unreachable!() }
    fn write_whole_synced(&self, _path: &Path, _bytes: &[u8]) -> io::Result<()> { unreachable!() }
    fn create_dir(&self, _path: &Path) -> io::Result<()> { unreachable!() }
    fn remove_dir(&self, _path: &Path) -> io::Result<()> { unreachable!() }
    fn canonicalize(&self, _path: &Path) -> io::Result<PathBuf> { unreachable!() }
}
