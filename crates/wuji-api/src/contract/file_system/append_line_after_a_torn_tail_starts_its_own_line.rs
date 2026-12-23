use crate::contract::FileSystemOwner;

pub fn append_line_after_a_torn_tail_starts_its_own_line<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let path = owner.root().join("log");
    fs.write_whole(&path, b"one\ntor").unwrap();
    fs.append_line(&path, b"two").unwrap();
    assert_eq!(fs.read(&path).unwrap(), Some(b"one\ntor\ntwo\n".to_vec()));

    let fresh = owner.root().join("missing/log");
    fs.append_line(&fresh, b"one").unwrap();
    assert_eq!(fs.read(&fresh).unwrap(), Some(b"one\n".to_vec()));
}
