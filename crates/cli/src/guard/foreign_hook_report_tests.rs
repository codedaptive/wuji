// codechi:test zit
//! foreign_hook_report: a line per foreign hook, the repository's hooks as owner, a next that chains them.

use std::path::PathBuf;

use super::foreign_hook_report;
use verbs::report::{ExitCode, Report};

const NEXT: &str =
    "move the repository's own hooks to their own folder, then ccwuji guard install --actor <name> \
     --chain <that folder>";

#[test]
fn a_line_per_foreign_hook_and_one_next() {
    let cases: &[(&[&str], &[&str])] = &[
        (
            &["/r/.git/hooks/pre-push"],
            &["/r/.git/hooks/pre-push is a hook Wuji did not write; Wuji never overwrites one"],
        ),
        (
            &["/r/hooks/reference-transaction", "/r/hooks/pre-push"],
            &[
                "/r/hooks/reference-transaction is a hook Wuji did not write; Wuji never overwrites one",
                "/r/hooks/pre-push is a hook Wuji did not write; Wuji never overwrites one",
            ],
        ),
    ];
    for (paths, lines) in cases {
        let foreign: Vec<PathBuf> = paths.iter().map(PathBuf::from).collect();
        assert_eq!(
            foreign_hook_report(&foreign),
            Report {
                verb: "guard".to_string(),
                exit: ExitCode::Refused,
                outcome: "foreign-hook".to_string(),
                lines: lines.iter().map(ToString::to_string).collect(),
                owner: Some("the repository's own hooks".to_string()),
                next: NEXT.to_string(),
                fields: Vec::new(),
            },
            "{paths:?}"
        );
    }
}
