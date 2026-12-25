// codechi:test zut
use wuji_types::{GitError, Oid};

use super::origin_tip;

#[test]
fn origin_tip_reads_the_local_branch_and_preserves_the_result() {
    let tip = Oid::parse("1111111111111111111111111111111111111111").unwrap();
    let error = GitError { args: vec!["rev-parse".into()], code: Some(128), stderr: "read failed".into() };
    for (branch, expected_ref, expected) in [
        ("main", "refs/heads/main", Ok(Some(tip.clone()))),
        ("trunk/next", "refs/heads/trunk/next", Ok(Some(tip))),
        ("missing", "refs/heads/missing", Ok(None)),
        ("broken", "refs/heads/broken", Err(error)),
    ] {
        let mut asked = String::new();
        let result = origin_tip(branch, |rev| {
            asked = rev.to_string();
            expected.clone()
        });
        assert_eq!(asked, expected_ref, "{branch}");
        assert_eq!(result, expected, "{branch}");
    }
}
