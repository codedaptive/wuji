use crate::contract::FileSystemOwner;

pub fn read_list_and_entry_of_nothing_answer_none<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let path = owner.root().join("absent");
    assert_eq!(fs.read(&path).unwrap(), None);
    assert_eq!(fs.list(&path).unwrap(), None);
    assert_eq!(fs.entry(&path).unwrap(), None);
}
