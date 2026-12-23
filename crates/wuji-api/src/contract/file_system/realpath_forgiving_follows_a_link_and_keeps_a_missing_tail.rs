use crate::contract::FileSystemOwner;

pub fn realpath_forgiving_follows_a_link_and_keeps_a_missing_tail<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let root = owner.root();
    fs.create_dir_all(&root.join("real/sub")).unwrap();
    owner.make_link(&root.join("real"), &root.join("link"));
    let base = fs.realpath_forgiving(root);
    let base = base.to_str().unwrap();
    for (given, want) in [
        ("real/sub/../sub", "real/sub"),
        ("real/gone/tail", "real/gone/tail"),
        ("real/sub/../gone", "real/gone"),
        ("link/gone/tail", "real/gone/tail"),
        ("link/sub", "real/sub"),
        ("link/sub/../gone", "real/gone"),
    ] {
        let expected = format!("{base}/{want}");
        let answer = fs.realpath_forgiving(&root.join(given));
        assert_eq!(answer.to_str(), Some(expected.as_str()), "{given}");
    }
}
