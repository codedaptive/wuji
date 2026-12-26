use crate::contract::FileSystemOwner;

pub fn realpath_forgiving_beneath_a_marked_folder_answers_the_mark_then_the_tail<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let root = owner.root();
    let m = root.join("m");
    fs.create_dir_all(&root.join("out")).unwrap();
    fs.create_dir_all(&m).unwrap();
    owner.make_link(&root.join("out"), &m.join("x"));
    if !owner.make_unreadable(&m) {
        eprintln!("realpath_forgiving_beneath_a_marked_folder_answers_the_mark_then_the_tail: skipped, this owner cannot make a folder unreadable on this OS");
        return;
    }
    let base = fs.realpath_forgiving(root);
    let base = base.to_str().unwrap();
    let expected = format!("{base}/m/x");
    assert_eq!(fs.realpath_forgiving(&m.join("x")).to_str(), Some(expected.as_str()));
}
