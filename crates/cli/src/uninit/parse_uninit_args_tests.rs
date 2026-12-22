// codechi:test zut
use super::parse_uninit_args;

#[test]
fn parse_uninit_args_cases() {
    for (words, dash_dash, expected) in [
        (vec![], None, Ok(())),
        (vec!["extra"], None, Err("unexpected word \"extra\"")),
        (vec![], Some(0), Err("uninit takes no `--`")),
    ] {
        let words = words.into_iter().map(str::to_string).collect::<Vec<_>>();
        assert_eq!(parse_uninit_args(&words, dash_dash), expected.map_err(str::to_string), "{words:?}");
    }
}
