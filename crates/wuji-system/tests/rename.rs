// codechi:test zit
#[cfg(unix)]
mod support;

#[cfg(unix)]
#[test]
fn rename_refuses_a_nonempty_folder_in_the_way() {
    use std::{fs, io::ErrorKind};
    use wuji_api::FileSystem;

    let owner = support::Owner::fresh();
    let from = owner.root.join("from");
    let to = owner.root.join("to");
    fs::create_dir(&from).unwrap();
    fs::create_dir(&to).unwrap();
    fs::write(from.join("a.txt"), "from").unwrap();
    fs::write(to.join("b.txt"), "to").unwrap();

    let error = owner.system.rename(&from, &to).unwrap_err();

    assert_eq!(error.kind(), ErrorKind::DirectoryNotEmpty);
    #[cfg(target_os = "macos")]
    assert_eq!(error.raw_os_error(), Some(66));
    assert_eq!(fs::read_to_string(from.join("a.txt")).unwrap(), "from");
    assert_eq!(fs::read_to_string(to.join("b.txt")).unwrap(), "to");
    assert_eq!(fs::symlink_metadata(to.join("a.txt")).unwrap_err().kind(), ErrorKind::NotFound);
}
