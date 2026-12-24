use crate::contract::FileSystemOwner;

pub fn missing_folder_and_broken_link_are_not_runnable<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let missing = owner.root().join("missing");
    let folder = owner.root().join("folder");
    let was_executable = owner.root().join("was-executable");
    let link = owner.root().join("broken-link");
    fs.create_dir_all(&folder).unwrap();
    fs.write_whole_executable(&was_executable, b"contents").unwrap();
    assert!(fs.remove_file(&was_executable).unwrap());
    fs.create_dir_all(&was_executable).unwrap();
    owner.make_link(&missing, &link);
    for path in [&missing, &folder, &was_executable, &link] {
        assert!(!fs.runnable(path), "{path:?} is runnable");
    }
}
