// codechi:test zit
mod support;

use std::fs;
use std::path::Path;
use wuji_api::FileSystem;
use wuji_api::contract::FileSystemOwner;
use wuji_types::FsEntryKind;

#[test]
fn entry_of_a_link_reports_its_target_text_length() {
    let rows: [(&str, &str, bool, u64); 2] = [
        ("a link to a file", "target-file", false, 11),
        ("a link to a folder", "dir", true, 3),
    ];
    for (name, target, is_folder, len) in rows {
        let owner = support::Owner::fresh();
        let target_path = owner.root.join(target);
        if is_folder {
            fs::create_dir(&target_path).unwrap();
        } else {
            fs::write(&target_path, [0u8; 40]).unwrap();
        }
        let link = owner.root.join("link");
        owner.make_link(Path::new(target), &link);
        let facts = owner.system.entry(&link).unwrap().unwrap();
        assert_eq!(facts.kind, FsEntryKind::Link, "{name}");
        assert_eq!(facts.len, len, "{name}");
    }
}
