use crate::contract::FileSystemOwner;
use std::io::ErrorKind;

pub fn remove_tree_of_an_unreadable_folder_keeps_it<O: FileSystemOwner>(make: impl Fn() -> O) {
    let mut failures = Vec::new();
    for (name, folder, marked, parent, entry) in [
        ("folder marked", "gone", "gone", "", "gone"),
        ("inner folder marked", "tree", "tree/inner", "tree", "inner"),
    ] {
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let owner = make();
            let fs = owner.file_system();
            let root = owner.root();
            fs.write_whole(&root.join(marked).join("f"), b"x").unwrap();
            if name == "inner folder marked" {
                fs.write_whole(&root.join("tree/sibling"), b"x").unwrap();
            }
            if !owner.make_unreadable(&root.join(marked)) {
                eprintln!("remove_tree_of_an_unreadable_folder_keeps_it: skipped, this owner cannot make a folder unreadable on this OS");
                return;
            }
            assert_eq!(fs.remove_tree(&root.join(folder)).map_err(|e| e.kind()), Err(ErrorKind::PermissionDenied), "{name}");
            assert!(fs.list(&root.join(parent)).unwrap().unwrap().iter().any(|item| item == entry), "{name}");
        })).is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}
