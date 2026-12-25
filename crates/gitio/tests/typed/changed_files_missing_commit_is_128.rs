// codechi:test zit
use wuji_api::GitHistory;
use crate::fixture::{commit, repo, tree};
use wuji_types::Oid;

#[test]
fn changed_files_missing_commit_is_128() {
    crate::rows([("missing base", true), ("missing tip", false)], |missing_base| {
        let r = repo();
        let base = commit(&r.git, &tree(&r.git, &[("a", b"base\n")]), &[], "base\n");
        let right = commit(&r.git, &tree(&r.git, &[("a", b"right\n")]), std::slice::from_ref(&base), "right\n");
        let missing = Oid::parse(&"f".repeat(base.as_str().len())).unwrap();
        let (a, b) = if missing_base { (&missing, &right) } else { (&base, &missing) };
        let error = r.git.changed_files(a, b).unwrap_err();
        assert_eq!(error.code, Some(128));
        assert!(error.stderr.contains(missing.as_str()), "{}", error.stderr);
    });
}
