// codechi:test zut

use std::path::Path;
use wuji_types::{GitError, Oid, SnapshotError};
use super::index_not_set_lines;

#[test]
fn index_not_set_lines_say_where_the_branch_stands() {
    let git = || GitError::no_folder(Path::new("/w/cli"));
    let rows = [
        ("index", SnapshotError::IndexNotSet { commit: Oid::parse("0123456789abcdef0123456789abcdef01234567").unwrap(), error: git() }, vec!["the branch stands at commit 0123456789abcdef0123456789abcdef01234567; the snapshot ref may have moved"]),
        ("git", SnapshotError::Git(git()), vec![]),
    ];
    for (case, error, expected) in rows {
        assert_eq!(index_not_set_lines(&error), expected, "{case}");
    }
}
