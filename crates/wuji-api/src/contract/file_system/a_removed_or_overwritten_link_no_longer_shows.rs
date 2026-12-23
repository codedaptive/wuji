use crate::contract::FileSystemOwner;
use wuji_types::{EntryFacts, FsEntryKind};

pub fn a_removed_or_overwritten_link_no_longer_shows<O: FileSystemOwner>(make: impl Fn() -> O) {
    for action in ["remove_file", "remove_tree", "rename", "write_whole"] {
        let owner = make();
        let fs = owner.file_system();
        let folder = owner.root().join("box");
        let target = owner.root().join("real");
        let link = folder.join("link");
        fs.create_dir_all(&folder).unwrap();
        fs.write_whole(&target, b"original").unwrap();
        owner.make_link(&target, &link);
        assert_eq!(fs.list(&folder).unwrap().unwrap(), ["link"], "{action}");
        let root = fs.realpath_forgiving(owner.root());
        let (entry, names, bytes) = match action {
            "remove_file" => {
                assert!(fs.remove_file(&link).unwrap());
                (None, vec![], 0)
            }
            "remove_tree" => {
                assert!(fs.remove_tree(&link).unwrap());
                (None, vec![], 0)
            }
            "rename" => {
                let dest = folder.join("new");
                fs.write_whole(&dest, b"old").unwrap();
                fs.rename(&link, &dest).unwrap();
                let len = u64::try_from(target.as_os_str().len()).unwrap();
                let moved = EntryFacts { kind: FsEntryKind::Link, len, target: Some(target.clone()) };
                assert_eq!(fs.entry(&dest).unwrap(), Some(moved));
                assert_eq!(fs.realpath_forgiving(&dest), root.join("real"));
                (None, vec!["new"], len)
            }
            "write_whole" => {
                fs.write_whole(&link, b"abc").unwrap();
                let written = EntryFacts { kind: FsEntryKind::File, len: 3, target: None };
                (Some(written), vec!["link"], 3)
            }
            _ => unreachable!(),
        };
        assert_eq!(fs.entry(&link).unwrap(), entry, "{action}");
        assert_eq!(fs.list(&folder).unwrap().unwrap(), names, "{action}");
        assert_eq!(fs.measure_tree(&folder, &[]).unwrap().bytes, bytes, "{action}");
        assert_eq!(fs.realpath_forgiving(&link), root.join("box/link"), "{action}");
        assert_eq!(fs.read(&target).unwrap().unwrap(), b"original", "{action}");
    }
}
