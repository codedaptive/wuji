// codechi:test zit
use crate::support::{remove, tree_names, write, Fixture};
use snapshot::snapshot_folder;

#[test]
fn candidates_under_a_replaced_parent_or_now_plain_directories_do_not_become_size_refusals() {
    let large = vec![b'p'; 64];    for (row, before, after, expected) in [
        ("under-file", "probe/leaf", "probe", ["probe", "root.txt"].as_slice()),
        ("directory", "probe", "probe/inner", ["probe/inner", "root.txt"].as_slice()),
    ] {
        let f = Fixture::new(&[(before, &large)]);
        remove(&f, "probe");
        write(&f, after, b"");
        let saved = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], 0).unwrap();
        assert!(saved.written, "{row}");
        assert!(saved.refused.is_empty(), "{row}: {:?}", saved.refused);
        assert_eq!(tree_names(&f, &saved.tree), expected, "{row}");
    }
}
