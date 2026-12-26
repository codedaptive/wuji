use crate::contract::FileSystemOwner;
use wuji_types::{clone_folder_not_opened, clone_holder_not_made, clonefile_refused, BuildDirClone, DENIED};

pub fn clone_tree_into_a_marked_destination_is_refused_never_kept<O: FileSystemOwner>(make: impl Fn() -> O) {
    for (row, mark, dir) in [
        ("marked folder root", None, "build"),
        ("marked holder", Some("a"), "a/build"),
        ("marked ancestor of the holder", Some("a"), "a/b/build"),
    ] {
        let owner = make();
        if !owner.clones() {
            eprintln!("clone_tree_into_a_marked_destination_is_refused_never_kept: skipped, this owner does not clone on this OS");
            return;
        }
        let fs = owner.file_system();
        let root = owner.root();
        let parent = root.join("parent");
        let folder = root.join("folder");
        let target = folder.join(dir);
        fs.write_whole(&parent.join(dir).join("f"), b"new").expect(row);
        fs.write_whole(&target.join("f"), b"old").expect(row);
        let mark = mark.map_or_else(|| folder.clone(), |part| folder.join(part));
        if !owner.make_unreadable(&mark) {
            eprintln!("clone_tree_into_a_marked_destination_is_refused_never_kept: skipped, this owner cannot make a folder unreadable on this OS");
            return;
        }
        let why = match row {
            "marked folder root" => clone_folder_not_opened(&folder, DENIED),
            "marked holder" => clonefile_refused(DENIED),
            "marked ancestor of the holder" => clone_holder_not_made(target.parent().unwrap(), DENIED),
            _ => unreachable!("{row}"),
        };
        assert_eq!(fs.clone_tree(&parent, &folder, dir), BuildDirClone::Refused { dir: dir.into(), why }, "{row}");
    }
}
