// codechi:test zit
use ccvcslib::RevisionEntryKind;

use crate::tree_entry_kind_from_revision_entry_kind::tree_entry_kind_from_revision_entry_kind;
use wuji_types::TreeEntryKind;

#[test]
fn converts_revision_entry_kind_one_for_one() {
    let cases = [
        ("file", RevisionEntryKind::File, TreeEntryKind::File),
        ("executable", RevisionEntryKind::ExecutableFile, TreeEntryKind::ExecutableFile),
        ("link", RevisionEntryKind::Link, TreeEntryKind::Link),
        ("nested repository", RevisionEntryKind::NestedRepository, TreeEntryKind::NestedRepository),
        ("folder", RevisionEntryKind::Folder, TreeEntryKind::Folder),
    ];
    for (name, input, expected) in cases {
        assert_eq!(tree_entry_kind_from_revision_entry_kind(input), expected, "{name}");
    }
}
