// codechi:test zut
use crate::test_files::TestFiles;
use std::path::Path;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRepo};
use wuji_types::FolderMoveOutcome::{Moved, Refused};

#[test]
fn folder_move_plan() {
    let old = Some("old");
    let new = Some("new");
    let edit = Some("edit");
    let refused = Refused(vec!["p".into()]);
    for (case, before, after, index, local, receipt, outcome, staged, disk) in [
        ("already staged", old, new, new, edit, false, Moved, new, edit),
        ("removed without retry", old, None, None, edit, true, Moved, None, edit),
        ("staged edit", old, new, edit, old, false, refused.clone(), edit, old),
        ("staged deletion", old, new, None, None, false, refused.clone(), None, None),
        ("tracked receipt edit", old, new, old, edit, true, refused.clone(), old, edit),
        ("missing", old, new, old, None, false, refused.clone(), old, None),
        ("already deleted", old, None, old, None, false, Moved, None, None),
        ("identical untracked", None, new, None, new, false, Moved, new, new),
        ("untracked", None, new, None, edit, false, refused, None, edit),
        ("receipt", None, new, None, edit, true, Moved, new, new),
    ] {
        let (git, files) = TestFiles::repo();
        let root = git.repo();
        let tree = |text: Option<&str>| {
            let entries = text.map(|s| ("p".into(), git.write_blob(s.as_bytes()).unwrap()));
            git.tree_of_files(entries.as_slice()).unwrap()
        };
        git.set_index(root, &tree(index)).unwrap();
        if let Some(text) = local {
            files.write_whole(&root.join("p"), text.as_bytes()).unwrap();
        }
        let result = git.folder_move_with_receipts(root, &tree(before), &tree(after), &|path| {
            receipt && path == Path::new("p")
        }).unwrap();
        assert_eq!(result, outcome, "{case}");
        assert_eq!(git.index_tree(root).unwrap(), tree(staged), "{case}");
        assert_eq!(files.read(&root.join("p")).unwrap().as_deref(), disk.map(str::as_bytes), "{case}");
    }
}
