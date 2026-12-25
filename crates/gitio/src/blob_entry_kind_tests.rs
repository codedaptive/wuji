// codechi:test zit
use ccvcslib::RevisionEntryKind;

use crate::blob_entry_kind::blob_entry_kind;
use wuji_types::TreeEntryKind;

#[test]
fn chooses_or_refuses_each_kind() {
    let cases = [
        ("file", Some(TreeEntryKind::File), Some(RevisionEntryKind::File)),
        ("executable", Some(TreeEntryKind::ExecutableFile), Some(RevisionEntryKind::ExecutableFile)),
        ("absent", None, None),
        ("link", Some(TreeEntryKind::Link), None),
        ("folder", Some(TreeEntryKind::Folder), None),
        ("nested repository", Some(TreeEntryKind::NestedRepository), None),
    ];
    for (name, input, expected) in cases {
        let path = format!("dir/{name}");
        match (blob_entry_kind(&path, input), expected) {
            (Ok(kind), Some(expected)) => assert_eq!(kind, expected, "{name}"),
            (Err(error), None) => {
                assert!(error.stderr.contains(&path), "{name}: {}", error.stderr);
                assert_eq!(error.code, None, "{name}");
            }
            (answer, expected) => panic!("{name}: {answer:?}, expected {expected:?}"),
        }
    }
}
