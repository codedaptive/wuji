use crate::contract::FileSystemOwner;

pub fn read_follows_a_link_to_a_file<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let file = owner.root().join("file");
    let link = owner.root().join("link");
    fs.write_whole(&file, b"contents").unwrap();
    owner.make_link(&file, &link);
    assert_eq!(fs.read(&link).unwrap(), Some(b"contents".to_vec()));
}
