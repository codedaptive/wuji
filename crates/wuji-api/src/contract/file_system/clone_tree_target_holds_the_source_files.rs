use crate::contract::FileSystemOwner;
use wuji_types::BuildDirClone::{Absent, Copied, Kept, Shared};

pub fn clone_tree_target_holds_the_source_files<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let parent = owner.root().join("parent");
    let folder = owner.root().join("folder");
    fs.create_dir_all(&folder).unwrap();
    fs.create_dir_all(&parent.join("target/sub")).unwrap();
    let files = [("target/a", b"outer"), ("target/sub/b", b"inner")];
    for (name, bytes) in files {
        fs.write_whole(&parent.join(name), bytes).unwrap();
    }
    assert!(matches!(fs.clone_tree(&parent, &folder, "target"), Shared { dir } | Copied { dir } if dir == "target"));
    for (name, bytes) in files {
        assert_eq!(fs.read(&folder.join(name)).unwrap(), Some(bytes.to_vec()));
    }
    assert_eq!(fs.clone_tree(&parent, &folder, "target"), Kept { dir: "target".into() });
    assert_eq!(fs.clone_tree(&parent, &folder, "absent"), Absent { dir: "absent".into() });
}
