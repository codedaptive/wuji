use wuji_types::PathKind::{File, Folder, Gitlink};

use super::cone_kind;

#[test]
fn an_index_file_takes_precedence_otherwise_the_tree_decides() {
    for (index, tree, expected) in [
        (Some(File), None, Some(File)),
        (None, Some(File), Some(File)),
        (Some(File), Some(File), Some(File)),
        (Some(Folder), Some(File), Some(File)),
        (Some(File), Some(Folder), Some(File)),
        (Some(Folder), Some(Folder), Some(Folder)),
        (None, None, None),
        (None, Some(Gitlink), Some(Gitlink)),
        (Some(Folder), None, None),
    ] {
        assert_eq!(cone_kind(index, tree), expected, "index={index:?}, tree={tree:?}");
    }
}
