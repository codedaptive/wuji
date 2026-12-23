use crate::contract::FileSystemOwner;

pub fn list_follows_a_link_to_a_folder<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let folder = owner.root().join("dir");
    let link = owner.root().join("link");
    fs.create_dir_all(&folder).unwrap();
    for name in ["z", "a"] {
        fs.write_whole(&folder.join(name), b"data").unwrap();
    }
    owner.make_link(&folder, &link);
    assert_eq!(fs.list(&link).unwrap(), Some(vec!["a".into(), "z".into()]));
}
