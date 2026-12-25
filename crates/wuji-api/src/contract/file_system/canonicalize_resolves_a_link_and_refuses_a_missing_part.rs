use crate::contract::FileSystemOwner;
use std::io::ErrorKind;

pub fn canonicalize_resolves_a_link_and_refuses_a_missing_part<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let target = owner.root().join("real");
    let link = owner.root().join("link");
    fs.create_dir_all(&target).unwrap();
    owner.make_link(&target, &link);
    let resolved = fs.canonicalize(&link).unwrap();
    assert!(resolved.ends_with("real"));
    assert_eq!(resolved, fs.canonicalize(&target).unwrap());
    assert_eq!(fs.canonicalize(&link.join("missing/tail")).unwrap_err().kind(), ErrorKind::NotFound);
}
