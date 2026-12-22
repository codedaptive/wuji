// codechi:test zit
//! with_repeat_next: a next ending with the plain repeat ends with the resolution's repeat instead; any other next,
//! the plain repeat mid-string included, stays as it was.

use super::with_repeat_next;
use crate::report::{ExitCode, Report};

const PLAIN: &str = "ccwuji land abc --actor <name>";
const REPEAT: &str = "ccwuji land abc --resolution def --actor <name>";

fn refused(next: &str) -> Report {
    Report {
        verb: "land".to_string(),
        exit: ExitCode::Busy,
        outcome: "busy".to_string(),
        lines: vec!["change x's landing is in flight on integration".to_string()],
        owner: None,
        next: next.to_string(),
        fields: Vec::new(),
    }
}

#[test]
fn with_repeat_next_replaces_only_a_trailing_plain_repeat() {
    let rows = [
        (
            "finish that landing first, then ccwuji land abc --actor <name>",
            "finish that landing first, then ccwuji land abc --resolution def --actor <name>",
        ),
        (
            "fix the conflict in the change's zone through a request",
            "fix the conflict in the change's zone through a request",
        ),
        (
            "set one with ccwuji init --require-land <name> --require-publish <name> --replace, or --require-none",
            "set one with ccwuji init --require-land <name> --require-publish <name> --replace, or --require-none",
        ),
        (
            "ccwuji land abc --actor <name> once the batch is kept",
            "ccwuji land abc --actor <name> once the batch is kept",
        ),
    ];
    for (given, expected) in rows {
        assert_eq!(with_repeat_next(refused(given), PLAIN, REPEAT), refused(expected), "{given}");
    }
}
