use crate::contract::FileSystemOwner;

pub fn rename_moves_a_file<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let from = owner.root().join("from");
    let to = owner.root().join("to");
    fs.write_whole(&from, b"data").unwrap();
    fs.rename(&from, &to).unwrap();
    assert_eq!(fs.read(&from).unwrap(), None);
    assert_eq!(fs.read(&to).unwrap(), Some(b"data".to_vec()));
}
