use crate::contract::FileSystemOwner;
use wuji_types::FsEntryKind;

pub fn entry_tells_a_file_a_folder_and_a_link_apart<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let file = owner.root().join("file");
    fs.write_whole(&file, b"hello").unwrap();
    let facts = fs.entry(&file).unwrap().unwrap();
    assert_eq!(facts.kind, FsEntryKind::File);
    assert_eq!(facts.len, 5);
    assert_eq!(facts.target, None);

    let folder = owner.root().join("folder");
    fs.create_dir_all(&folder).unwrap();
    assert_eq!(fs.entry(&folder).unwrap().unwrap().kind, FsEntryKind::Folder);

    let link = owner.root().join("link");
    owner.make_link(&file, &link);
    let facts = fs.entry(&link).unwrap().unwrap();
    assert_eq!(facts.kind, FsEntryKind::Link);
    assert_eq!(facts.target, Some(file));
}
