// codechi:test zut
use super::parse_promote_args;

#[test]
fn parse_promote_args_cases() {
    for (words, expected) in [
        (vec!["main", "tip"], Ok(("main".into(), "tip".into()))),
        (vec![], Err("promote needs <branch> and <commit>".into())),
        (vec!["main"], Err("promote needs <branch> and <commit>".into())),
        (vec!["main", "tip", "more"], Err("unexpected word \"more\" after the commit".into())),
        (vec!["-x", "tip"], Err("unexpected word \"-x\"".into())),
        (vec!["main", "-"], Err("unexpected word \"-\"".into())),
        (vec!["main", "tip", "--force"], Err("unexpected word \"--force\"".into())),
    ] {
        let rest: Vec<_> = words.into_iter().map(String::from).collect();
        assert_eq!(parse_promote_args(&rest), expected, "{rest:?}");
    }
}
