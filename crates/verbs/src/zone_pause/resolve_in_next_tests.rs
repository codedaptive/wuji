// codechi:test zit

use std::path::Path;

use super::resolve_in_next;

#[test]
fn resolve_in_next_cds_to_the_folder_and_names_the_actor() {
    let rows = [
        (Path::new("/w/zone-a"), "cd /w/zone-a, then ccwuji resolve --actor <name>"),
        (Path::new("/w/zone a"), "cd \u{FDD0}/w/zone a\u{FDD1}, then ccwuji resolve --actor <name>"),
    ];
    for (folder, expected) in rows {
        assert_eq!(resolve_in_next(folder), expected, "{}", folder.display());
    }
}
