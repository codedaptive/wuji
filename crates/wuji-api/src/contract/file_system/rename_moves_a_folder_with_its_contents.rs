use crate::contract::FileSystemOwner;

pub fn rename_moves_a_folder_with_its_contents<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let old = owner.root().join("old");
    let new = owner.root().join("new");
    fs.write_whole(&old.join("file"), b"data").unwrap();
    fs.rename(&old, &new).unwrap();
    assert_eq!(fs.read(&new.join("file")).unwrap(), Some(b"data".to_vec()));
    assert_eq!(fs.read(&old.join("file")).unwrap(), None);
    assert_eq!(fs.entry(&old).unwrap(), None);
}
