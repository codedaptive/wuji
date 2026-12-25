use crate::contract::FileSystemOwner;
use std::io::ErrorKind;

pub fn write_new_creates_once_and_keeps_the_first_bytes<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let path = owner.root().join("file");
    fs.write_new(&path, b"first", None).unwrap();
    assert_eq!(fs.read(&path).unwrap().unwrap(), b"first");
    assert_eq!(fs.write_new(&path, b"next", None).unwrap_err().kind(), ErrorKind::AlreadyExists);
    assert_eq!(fs.read(&path).unwrap().unwrap(), b"first");
}
