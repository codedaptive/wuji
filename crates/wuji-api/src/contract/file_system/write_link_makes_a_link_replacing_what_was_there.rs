use crate::contract::FileSystemOwner;
use std::path::{Path, PathBuf};
use wuji_types::{EntryFacts, FsEntryKind};

pub fn write_link_makes_a_link_replacing_what_was_there<O: FileSystemOwner>(make: impl Fn() -> O) {
    let rows: [(&str, fn(&O, &Path)); 3] = [
        ("missing parent", |_, _| {}),
        ("over a file", |owner, link| {
            owner.file_system().write_whole(link, b"old").unwrap();
        }),
        ("over a link", |owner, link| {
            owner.file_system().create_dir_all(link.parent().unwrap()).unwrap();
            owner.make_link(Path::new("first"), link);
        }),
    ];
    for (name, setup) in rows {
        let owner = make();
        let fs = owner.file_system();
        let folder = owner.root().join("box");
        let link = folder.join("link");
        setup(&owner, &link);
        fs.write_link(&link, b"elsewhere/real").unwrap();
        let expected = EntryFacts {
            kind: FsEntryKind::Link,
            len: 14,
            target: Some(PathBuf::from("elsewhere/real")),
        };
        assert_eq!(fs.entry(&link).unwrap(), Some(expected), "{name}");
        assert_eq!(fs.list(&folder).unwrap().unwrap(), ["link"], "{name}");
        assert_eq!(fs.measure_tree(&folder, &[]).unwrap().bytes, 14, "{name}");
        assert!(fs.remove_file(&link).unwrap(), "{name}");
        assert_eq!(fs.entry(&link).unwrap(), None, "{name}");
    }
}
