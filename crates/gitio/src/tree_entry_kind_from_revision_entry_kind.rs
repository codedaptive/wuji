//! tree_entry_kind_from_revision_entry_kind: the kind in ccvcslib's answer to question 46 (`tree_entry`) as gitio's
//! TreeEntryKind.

use ccvcslib::RevisionEntryKind;
use wuji_types::TreeEntryKind;

/// Each of ccvcslib's kinds as the TreeEntryKind of the same name, one for one.
pub(crate) fn tree_entry_kind_from_revision_entry_kind(kind: RevisionEntryKind) -> TreeEntryKind {
    match kind {
        RevisionEntryKind::File => TreeEntryKind::File,
        RevisionEntryKind::ExecutableFile => TreeEntryKind::ExecutableFile,
        RevisionEntryKind::Link => TreeEntryKind::Link,
        RevisionEntryKind::NestedRepository => TreeEntryKind::NestedRepository,
        RevisionEntryKind::Folder => TreeEntryKind::Folder,
    }
}
