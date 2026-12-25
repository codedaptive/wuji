use crate::contract::FileSystemOwner;

pub fn write_whole_synced_replaces_the_whole_file<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let path = owner.root().join("missing/parents/file");
    for bytes in [b"first\x00\xff".as_slice(), b"next"] {
        fs.write_whole_synced(&path, bytes).unwrap();
        assert_eq!(fs.read(&path).unwrap().as_deref(), Some(bytes));
    }
}
