// codechi:test zit
use wuji_api::GitHistory;
use crate::fixture::{commit, repo, tree};

#[test]
fn range_diff_ranges() {
    let r = repo();
    let base = commit(&r.git, &tree(&r.git, &[]), &[], "base");
    let files = tree(&r.git, &[("file", b"added\n")]);
    let tip = commit(&r.git, &files, std::slice::from_ref(&base), "add file");
    assert!(r.git.range_diff_ranges(&base, &tip, &base, &tip).unwrap().contains(" = "));
}
