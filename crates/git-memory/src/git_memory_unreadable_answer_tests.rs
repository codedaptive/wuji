// codechi:test zut
use crate::GitMemory;
use wuji_api::GitObjects;
use wuji_types::TreeWithPathsAnswerError;

#[test]
fn unreadable_answer() {
    let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
    let old = git.write_blob(b"old").unwrap();
    let new = git.write_blob(b"new").unwrap();
    let base = git.tree_of_files(&[("a".into(), old.clone()), ("b".into(), old.clone())]).unwrap();
    let from = git.tree_of_files(&[("a".into(), new.clone())]).unwrap();
    let answered = git.tree_of_files(&[("a".into(), new), ("b".into(), old)]).unwrap();
    git.unreadable_answer("unexpected answer");
    for (case, expected) in [
        ("next call", Err(TreeWithPathsAnswerError::Unreadable { message: "unexpected answer".into() })),
        ("call after", Ok(answered)),
    ] {
        assert_eq!(git.tree_with_paths_answered(&base, &from, &["a".into()]), expected, "{case}");
    }
}
