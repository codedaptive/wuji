// codechi:test zit
//! parse_guard_args: install with and without --chain, status alone, and each word it refuses.

use super::parse_guard_args;
use crate::args::GuardSub;

type Parsed = Result<(GuardSub, Option<String>), String>;

#[test]
fn reads_the_sub_verb_and_installs_chain_and_refuses_each_other_word() {
    let chain = |folder: &str| Ok((GuardSub::Install, Some(folder.to_string())));
    let refused = |reason: &str| Err(reason.to_string());
    let cases: &[(&[&str], Parsed)] = &[
        (&["install"], Ok((GuardSub::Install, None))),
        (&["status"], Ok((GuardSub::Status, None))),
        (&["install", "--chain", "own-hooks"], chain("own-hooks")),
        (&["install", "--chain", "/abs/hooks"], chain("/abs/hooks")),
        (&["install", "--chain"], refused("--chain needs a value")),
        (&["install", "--chain", ""], refused("--chain needs a non-empty value")),
        (&["install", "--chain", "a", "--chain", "b"], refused("--chain is given twice")),
        (&["install", "now"], refused("unexpected word \"now\" in guard install")),
        (&["install", "--chain", "a", "b"], refused("unexpected word \"b\" in guard install")),
        (&["status", "--all", "x"], refused("unexpected word \"--all\" in guard status")),
        (&["status", "--chain", "a"], refused("unexpected word \"--chain\" in guard status")),
    ];
    for (words, expected) in cases {
        let rest: Vec<String> = words.iter().map(ToString::to_string).collect();
        assert_eq!(&parse_guard_args(&rest), expected, "{words:?}");
    }
}
