// codechi:test zit

use super::with_repeat_next;
use verbs::report::{ExitCode, Report};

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
            "ccwuji land abc --actor <name> once the batch is kept",
            "ccwuji land abc --actor <name> once the batch is kept",
        ),
    ];
    for (given, expected) in rows {
        assert_eq!(with_repeat_next(refused(given), PLAIN, REPEAT), refused(expected), "{given}");
    }
}
