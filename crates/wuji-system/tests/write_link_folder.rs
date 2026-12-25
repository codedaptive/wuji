// codechi:test zit
mod support;

use std::io::ErrorKind;
use wuji_api::FileSystem;

#[test]
fn write_link_refuses_a_folder_and_leaves_it() {
    let owner = support::Owner::fresh();
    let parent = owner.root.join("box");
    let link = parent.join("link");
    std::fs::create_dir_all(&link).unwrap();
    std::fs::write(link.join("file"), b"kept").unwrap();
    let err = owner.system.write_link(&link, b"elsewhere/real").unwrap_err();
    assert_eq!(err.kind(), ErrorKind::IsADirectory);
    assert!(std::fs::symlink_metadata(&link).unwrap().is_dir());
    assert_eq!(std::fs::read(link.join("file")).unwrap(), b"kept");
    assert_eq!(owner.system.list(&parent).unwrap().unwrap(), ["link"]);
}
