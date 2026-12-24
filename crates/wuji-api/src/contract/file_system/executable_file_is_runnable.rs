use crate::contract::FileSystemOwner;

pub fn executable_file_is_runnable<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let path = owner.root().join("executable");
    fs.write_whole_executable(&path, b"contents").unwrap();
    assert!(fs.runnable(&path));
}
