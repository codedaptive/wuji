use crate::fixture::{commit, repo, tree};
use crate::support::raw_opts;
use testkit::raw_git;

#[test]
fn is_sparse() {
    let mut failures = Vec::new();
    for (case, expected) in [("whole", false), ("sparse", true)] {
        let result = std::panic::catch_unwind(|| {
            let r = repo();
            let base = commit(&r.git, &tree(&r.git, &[("d/file", b"content\n"), ("e/file", b"out of cone\n")]), &[], "base\n");
            raw_git(&r.path, &["checkout", "--detach", base.as_str()], &raw_opts());
            if case == "sparse" {
                r.git.sparse_set(&r.path, &["d".into()]).unwrap();
            }
            assert_eq!(r.git.is_sparse(&r.path).unwrap(), expected);
        });
        if result.is_err() {
            failures.push(case);
        }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}
