// codechi:test rit
//! kind_why: each row a pair of entry kinds (T's, the folder's; None for no entry) and the why from SPEC-join
//! WO-join-10's "Which paths".

use super::kind_why;
use gitio::TreeEntryKind;

#[test]
fn only_two_files_or_two_executable_files_are_not_left_whole() {
    use TreeEntryKind::{ExecutableFile, File, Folder, Link, NestedRepository};
    let rows = [
        ("two files", Some(File), Some(File), None),
        ("two executable files", Some(ExecutableFile), Some(ExecutableFile), None),
        ("a new file", None, Some(File), Some("a new file")),
        ("a new executable file", None, Some(ExecutableFile), Some("a new file")),
        ("a new link", None, Some(Link), Some("a changed file kind")),
        ("a new nested repository", None, Some(NestedRepository), Some("a changed file kind")),
        ("a new folder", None, Some(Folder), Some("a changed file kind")),
        ("a deleted file", Some(File), None, Some("a deleted file")),
        ("a deleted executable file", Some(ExecutableFile), None, Some("a deleted file")),
        ("a deleted link", Some(Link), None, Some("a changed file kind")),
        ("a deleted nested repository", Some(NestedRepository), None, Some("a changed file kind")),
        ("a deleted folder", Some(Folder), None, Some("a changed file kind")),
        ("a file made executable", Some(File), Some(ExecutableFile), Some("a changed file kind")),
        ("an executable file made plain", Some(ExecutableFile), Some(File), Some("a changed file kind")),
        ("a file made a link", Some(File), Some(Link), Some("a changed file kind")),
        ("a link made a file", Some(Link), Some(File), Some("a changed file kind")),
        ("a link to a link", Some(Link), Some(Link), Some("a changed file kind")),
        ("a file made a folder", Some(File), Some(Folder), Some("a changed file kind")),
        ("a folder to a folder", Some(Folder), Some(Folder), Some("a changed file kind")),
        ("a nested repository to a nested repository", Some(NestedRepository), Some(NestedRepository), Some("a changed file kind")),
        ("a nested repository made a file", Some(NestedRepository), Some(File), Some("a changed file kind")),
    ];
    for (name, t, folder, expected) in rows {
        assert_eq!(kind_why(t, folder), expected, "{name}");
    }
}
