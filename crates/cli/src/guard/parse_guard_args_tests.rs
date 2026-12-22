// codechi:test zit
use super::{parse_guard_args, GuardArgs};
use crate::args::GuardSub;

type Parsed = Result<GuardArgs, String>;

#[test]
fn reads_the_sub_verb_and_installs_chain_and_refuses_each_other_word() {
    let install = |chain, protect| Ok(GuardArgs { command: GuardSub::Install, chain, protect });
    let chain = |folder: &str| install(Some(folder.to_string()), None);
    let refused = |reason: &str| Err(reason.to_string());
    let cases: &[(&[&str], Parsed)] = &[
        (&["install"], install(None, None)),
        (&["status"], Ok(GuardArgs { command: GuardSub::Status, chain: None, protect: None })),
        (
            &["install", "--protect", "stable", "--chain", "hooks", "--protect", "beta", "--protect", "stable"],
            install(Some("hooks".into()), Some(vec!["stable".into(), "beta".into()])),
        ),
        (&["install", "--protect-none"], install(None, Some(vec![]))),
        (&["install", "--protect"], refused("--protect needs a value")),
        (&["install", "--protect", ""], refused("--protect needs a non-empty value")),
        (&["install", "--protect-none", "--protect-none"], refused("--protect-none is given twice")),
        (&["install", "--protect", "a", "--protect-none"], refused("--protect-none is refused with --protect")),
        (&["install", "--protect-none", "--protect", "a"], refused("--protect-none is refused with --protect")),
        (&["status", "--protect", "a"], refused("unexpected word \"--protect\" in guard status")),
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
