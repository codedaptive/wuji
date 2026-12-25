use crate::contract::FileSystemOwner;

pub fn remove_dir_removes_only_an_empty_folder<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let folder = owner.root().join("folder");
    let file = folder.join("file");
    fs.write_whole(&file, b"keep").unwrap();
    assert!(fs.remove_dir(&folder).is_err());
    assert_eq!(fs.read(&file).unwrap().unwrap(), b"keep");
    fs.remove_file(&file).unwrap();
    fs.remove_dir(&folder).unwrap();
    assert_eq!(fs.entry(&folder).unwrap(), None);
    assert!(fs.list(owner.root()).unwrap().unwrap().is_empty());
    assert!(fs.remove_dir(&folder).is_err());
}
