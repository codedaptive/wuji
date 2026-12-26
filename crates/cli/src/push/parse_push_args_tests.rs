// codechi:test zut
use super::parse_push_args;

#[test]
fn push_takes_one_branch_and_an_optional_remote() {
    for (case, words, expected) in [
        ("short", vec!["main"], Some(("main", None))),
        ("full", vec!["refs/heads/main"], Some(("main", None))),
        ("override", vec!["main", "--remote", "cloud"], Some(("main", Some("cloud")))),
        ("remote-first", vec!["--remote", "up", "refs/heads/work"], Some(("work", Some("up")))),
        ("missing", vec![], None),
        ("empty", vec!["refs/heads/"], None),
        ("extra", vec!["main", "other"], None),
        ("unknown", vec!["--force"], None),
        ("no-name", vec!["main", "--remote"], None),
        ("empty-name", vec!["main", "--remote", ""], None),
        ("flag-as-name", vec!["main", "--remote", "--force"], None),
        ("duplicate", vec!["main", "--remote", "up", "--remote", "cloud"], None),
    ] {
        let rest = words.into_iter().map(String::from).collect::<Vec<_>>();
        match expected {
            Some((branch, remote)) => {
                assert_eq!(parse_push_args(&rest), Ok((branch.into(), remote.map(String::from))), "{case}");
            }
            None => assert!(parse_push_args(&rest).is_err_and(|reason| !reason.is_empty()), "{case}"),
        }
    }
}
