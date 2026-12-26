// codechi:test zut
use super::folder_answered_tree;
use git_memory::GitMemory;
use std::path::{Path, PathBuf};
use system_memory::Memory;
use wuji_api::{FileSystem, GitObjects};
use wuji_types::{GitError, Oid, TreeEntryKind, ZoneResolveError};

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
    let rows: [(&str, Entry, InFolder, Result<Entry, &str>); 9] = [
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
        ("a link with another target is refused", Some((Link, b"target")), InFolder::Link(b"elsewhere"), Err(link_refused)),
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
