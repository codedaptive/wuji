use crate::contract::FileSystemOwner;

pub fn list_is_sorted<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    for name in ["b", "c", "a"] {
        fs.write_whole(&owner.root().join(name), b"data").unwrap();
    }
    assert_eq!(fs.list(owner.root()).unwrap().unwrap(), ["a", "b", "c"]);
}
