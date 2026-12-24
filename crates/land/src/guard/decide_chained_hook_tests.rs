// codechi:test zut
//! decide_chained_hook: no chain, a refusal, a name that is not a git hook's or a file git would not run gives
//! None; otherwise the chain's file, resolved against the worktree top.

use std::path::{Path, PathBuf};

use super::decide_chained_hook::decide_chained_hook;
use super::GuardVerdict;

type Case = (&'static str, Option<GuardVerdict>, Option<&'static str>, bool, Option<&'static str>);

#[test]
fn picks_the_chain_file_only_when_allowed_named_and_runnable() {
    let refuse = GuardVerdict::Refuse { why: "w".to_string(), owner: "o".to_string(), next: "n".to_string() };
    let cases: [Case; 9] = [
        ("pre-commit", None, None, true, None),
        ("pre-push", Some(GuardVerdict::Allow), None, true, None),
        ("pre-push", Some(refuse), Some(".githooks"), true, None),
        ("pre-push", Some(GuardVerdict::Allow), Some(".githooks"), true, Some("/top/.githooks/pre-push")),
        ("pre-commit", None, Some(".githooks"), true, Some("/top/.githooks/pre-commit")),
        ("post-merge", None, Some("/srv/hooks"), true, Some("/srv/hooks/post-merge")),
        ("../x", None, Some(".githooks"), true, None),
        ("not-a-hook", None, Some(".githooks"), true, None),
        ("pre-commit", None, Some(".githooks"), false, None),
    ];
    for (name, verdict, chain, runnable, want) in cases {
        let got = decide_chained_hook(name, verdict.as_ref(), chain, Path::new("/top"), |_| runnable);
        assert_eq!(got, want.map(PathBuf::from), "{name} {verdict:?} {chain:?} runnable={runnable}");
    }
}
