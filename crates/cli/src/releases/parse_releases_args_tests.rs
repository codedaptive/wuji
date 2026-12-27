// codechi:test zut
use super::parse_releases_args;

#[test]
fn parse_releases_args_cases() {
    for (words, expected) in [
        (vec![], Ok(())),
        (vec!["extra"], Err("unexpected word \"extra\"")),
        (vec!["--all", "extra"], Err("unexpected word \"--all\"")),
    ] {
        let words = words.into_iter().map(str::to_string).collect::<Vec<_>>();
        assert_eq!(parse_releases_args(&words), expected.map_err(str::to_string), "{words:?}");
    }
}
