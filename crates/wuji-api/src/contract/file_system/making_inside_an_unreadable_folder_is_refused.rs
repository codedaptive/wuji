use crate::contract::FileSystemOwner;
use std::io::ErrorKind;

pub fn making_inside_an_unreadable_folder_is_refused<O: FileSystemOwner>(make: impl Fn() -> O) {
    for name in
        ["create_dir", "create_dir_all", "write_new", "write_whole", "append_line", "write_link", "rename into"]
    {
        let owner = make();
        let fs = owner.file_system();
        let root = owner.root();
        let folder = root.join("m");
        let source = root.join("f");
        fs.create_dir_all(&folder).expect(name);
        fs.write_whole(&source, b"x").expect(name);
        if !owner.make_unreadable(&folder) {
            eprintln!("making_inside_an_unreadable_folder_is_refused: skipped, this owner cannot make a folder unreadable on this OS");
            return;
        }
        let result = match name {
            "create_dir" => fs.create_dir(&folder.join("new")),
            "create_dir_all" => fs.create_dir_all(&folder.join("new")),
            "write_new" => fs.write_new(&folder.join("new"), b"y", None),
            "write_whole" => fs.write_whole(&folder.join("new"), b"y"),
            "append_line" => fs.append_line(&folder.join("new"), b"y"),
            "write_link" => fs.write_link(&folder.join("new"), b"f"),
            "rename into" => fs.rename(&source, &folder.join("f")),
            _ => unreachable!("{name}"),
        };
        assert_eq!(result.map_err(|e| e.kind()), Err(ErrorKind::PermissionDenied), "{name}");
        assert_eq!(fs.read(&source).expect(name), Some(b"x".to_vec()), "{name}");
    }
}
