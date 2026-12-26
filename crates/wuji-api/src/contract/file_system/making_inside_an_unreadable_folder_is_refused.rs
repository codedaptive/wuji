use crate::contract::FileSystemOwner;
use std::io::ErrorKind;

pub fn making_inside_an_unreadable_folder_is_refused<O: FileSystemOwner>(make: impl Fn() -> O) {
    let mut failures = Vec::new();
    for name in ["create_dir", "write_new", "rename into"] {
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let owner = make();
            let fs = owner.file_system();
            let root = owner.root();
            let folder = root.join("m");
            let source = root.join("f");
            fs.create_dir_all(&folder).unwrap();
            fs.write_whole(&source, b"x").unwrap();
            if !owner.make_unreadable(&folder) {
                eprintln!("making_inside_an_unreadable_folder_is_refused: skipped, this owner cannot make a folder unreadable on this OS");
                return;
            }
            let result = match name {
                "create_dir" => fs.create_dir(&folder.join("new")),
                "write_new" => fs.write_new(&folder.join("new"), b"y", None),
                _ => fs.rename(&source, &folder.join("f")),
            };
            assert_eq!(result.map_err(|e| e.kind()), Err(ErrorKind::PermissionDenied), "{name}");
            assert_eq!(fs.read(&source).unwrap(), Some(b"x".to_vec()), "{name}");
        })).is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}
