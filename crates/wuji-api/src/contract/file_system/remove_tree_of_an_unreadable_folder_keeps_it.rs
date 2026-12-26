use crate::contract::FileSystemOwner;
use std::io::ErrorKind;
use wuji_types::FsEntryKind;

pub fn remove_tree_of_an_unreadable_folder_keeps_it<O: FileSystemOwner>(make: impl Fn() -> O) {
    for (name, folder, marked, parent, entry) in [
        ("folder marked", "gone", "gone", "", "gone"),
        ("inner folder marked", "tree", "tree/inner", "tree", "inner"),
    ] {
        let owner = make();
        let fs = owner.file_system();
        let root = owner.root();
        let folder = root.join(folder);
        let marked = root.join(marked);
        fs.write_whole(&marked.join("f"), b"x").expect(name);
        if name == "inner folder marked" {
            fs.write_whole(&root.join("tree/sibling"), b"x").expect(name);
        }
        if !owner.make_unreadable(&marked) {
            eprintln!("remove_tree_of_an_unreadable_folder_keeps_it: skipped, this owner cannot make a folder unreadable on this OS");
            return;
        }
        assert_eq!(fs.remove_tree(&folder).map_err(|e| e.kind()), Err(ErrorKind::PermissionDenied), "{name}");
        assert!(fs.list(&root.join(parent)).expect(name).expect(name).iter().any(|item| item == entry), "{name}");
        assert_eq!(fs.list(&marked).map_err(|e| e.kind()), Err(ErrorKind::PermissionDenied), "{name}");
        assert_eq!(fs.entry(&marked).expect(name).expect(name).kind, FsEntryKind::Folder, "{name}");
        assert_eq!(fs.measure_tree(&folder, &[]).map_err(|e| e.kind()), Err(ErrorKind::PermissionDenied), "{name}");
    }
}
