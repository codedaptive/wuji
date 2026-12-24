use crate::contract::FileSystemOwner;

pub fn ordinary_file_runnable_depends_on_platform<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let path = owner.root().join("ordinary");
    fs.write_whole(&path, b"contents").unwrap();
    #[cfg(unix)]
    assert!(!fs.runnable(&path));
    #[cfg(not(unix))]
    assert!(fs.runnable(&path));
}
