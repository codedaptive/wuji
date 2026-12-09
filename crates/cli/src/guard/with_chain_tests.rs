//! with_chain: the chain's fields always, its lines with a chain, and the next to install the unrun hooks on a Done
//! report only.

use land::GuardChainState;

use super::with_chain;
use crate::report::{ExitCode, OutValue, Report};

fn report(exit: ExitCode) -> Report {
    Report {
        verb: "guard".to_string(),
        exit,
        outcome: "installed".to_string(),
        lines: vec!["the guard is installed in /r/.git/hooks".to_string()],
        owner: None,
        next: "nothing to do".to_string(),
        fields: vec![("hooks_dir".to_string(), OutValue::Text("/r/.git/hooks".to_string()))],
    }
}

fn state(chain: Option<&str>, unrun: &[&str]) -> GuardChainState {
    GuardChainState { chain: chain.map(ToString::to_string), unrun: unrun.iter().map(ToString::to_string).collect() }
}

fn texts(items: &[&str]) -> OutValue {
    OutValue::Texts(items.iter().map(ToString::to_string).collect())
}

/// (exit, state, lines after the report's own, next, chain field, chain_unrun field)
type Case = (ExitCode, GuardChainState, &'static [&'static str], &'static str, OutValue, OutValue);

#[test]
fn appends_the_chain_fields_lines_and_next() {
    let hooks_dir = ("hooks_dir".to_string(), OutValue::Text("/r/.git/hooks".to_string()));
    let installed = "the guard is installed in /r/.git/hooks";
    let cases: [Case; 4] = [
        (ExitCode::Done, state(None, &[]), &[], "nothing to do", OutValue::Null, texts(&[])),
        (
            ExitCode::Done,
            state(Some("own-hooks"), &[]),
            &["chain own-hooks"],
            "nothing to do",
            OutValue::Text("own-hooks".to_string()),
            texts(&[]),
        ),
        (
            ExitCode::Done,
            state(Some("own-hooks"), &["post-commit", "post-merge"]),
            &[
                "chain own-hooks",
                "no hook of Wuji's runs own-hooks/post-commit",
                "no hook of Wuji's runs own-hooks/post-merge",
            ],
            "ccwuji guard install --actor <name> --chain own-hooks",
            OutValue::Text("own-hooks".to_string()),
            texts(&["post-commit", "post-merge"]),
        ),
        (
            ExitCode::Refused,
            state(Some("/abs/hooks"), &["post-merge"]),
            &["chain /abs/hooks", "no hook of Wuji's runs /abs/hooks/post-merge"],
            "nothing to do",
            OutValue::Text("/abs/hooks".to_string()),
            texts(&["post-merge"]),
        ),
    ];
    for (exit, chain_state, added, next, chain, unrun) in cases {
        let mut lines = vec![installed.to_string()];
        lines.extend(added.iter().map(ToString::to_string));
        assert_eq!(
            with_chain(report(exit), &chain_state),
            Report {
                verb: "guard".to_string(),
                exit,
                outcome: "installed".to_string(),
                lines,
                owner: None,
                next: next.to_string(),
                fields: vec![
                    hooks_dir.clone(),
                    ("chain".to_string(), chain),
                    ("chain_unrun".to_string(), unrun),
                ],
            },
            "{chain_state:?}"
        );
    }
}
