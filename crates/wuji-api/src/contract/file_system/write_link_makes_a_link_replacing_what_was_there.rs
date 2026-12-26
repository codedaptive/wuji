use crate::contract::FileSystemOwner;
use std::io::ErrorKind;
use std::path::Path;
use wuji_types::FsEntryKind;

type Row<O> = (&'static str, fn(&O, &Path), &'static [u8], Result<(), ErrorKind>);

pub fn write_link_makes_a_link_replacing_what_was_there<O: FileSystemOwner>(make: impl Fn() -> O) {
    let rows: &[Row<O>] = &[
        ("missing parent", |_, _| {}, b"elsewhere/real", Ok(())),
        ("over a file", |owner, link| {
            owner.file_system().write_whole(link, b"old").unwrap();
        }, b"elsewhere/real", Ok(())),
        ("over a link", |owner, link| {
            owner.file_system().create_dir_all(link.parent().unwrap()).unwrap();
            owner.make_link(Path::new("first"), link);
        }, b"elsewhere/real", Ok(())),
        ("over a folder", |owner, link| {
            owner.file_system().write_whole(&link.join("kept"), b"keep").unwrap();
        }, b"elsewhere/real", Err(ErrorKind::IsADirectory)),
        #[cfg(windows)]
        ("non-UTF-8 target", |owner, link| {
            owner.file_system().write_whole(link, b"old").unwrap();
        }, b"\xffx", Err(ErrorKind::InvalidData)),
    ];
    for &(name, setup, target, expected) in rows {
        let owner = make();
        let fs = owner.file_system();
        let folder = owner.root().join("box");
        let link = folder.join("link");
        setup(&owner, &link);
        let before = fs.entry(&link).unwrap();
        let result = fs.write_link(&link, target);
        let raw = result.as_ref().err().and_then(std::io::Error::raw_os_error);
        assert_eq!(result.map_err(|error| error.kind()), expected, "{name}: raw os error {raw:?}");
        if let Err(kind) = expected {
            let facts = fs.entry(&link).unwrap().unwrap();
            assert_eq!(Some(&facts), before.as_ref(), "{name}");
            match kind {
                ErrorKind::IsADirectory => {
                    assert_eq!(facts.kind, FsEntryKind::Folder, "{name}");
                    assert_eq!(fs.list(&link).unwrap().unwrap(), ["kept"], "{name}");
                    assert_eq!(fs.read(&link.join("kept")).unwrap().as_deref(), Some(&b"keep"[..]), "{name}");
                }
                ErrorKind::InvalidData => {
                    assert_eq!(facts.kind, FsEntryKind::File, "{name}");
                    assert_eq!(facts.len, 3, "{name}");
                    assert_eq!(fs.read(&link).unwrap().as_deref(), Some(&b"old"[..]), "{name}");
                }
                _ => unreachable!("{name}"),
            }
            continue;
        }
        let facts = fs.entry(&link).unwrap().unwrap();
        assert_eq!(facts.kind, FsEntryKind::Link, "{name}");
        assert_eq!(facts.len, 14, "{name}");
        #[cfg(windows)]
        let expected_target = b"elsewhere\\real";
        #[cfg(not(windows))]
        let expected_target = b"elsewhere/real";
        assert_eq!(facts.target.unwrap().as_os_str().as_encoded_bytes(), expected_target, "{name}");
        assert_eq!(fs.list(&folder).unwrap().unwrap(), ["link"], "{name}");
        assert_eq!(fs.measure_tree(&folder, &[]).unwrap().bytes, 14, "{name}");
        assert!(fs.remove_file(&link).unwrap(), "{name}");
        assert_eq!(fs.entry(&link).unwrap(), None, "{name}");
    }
}
