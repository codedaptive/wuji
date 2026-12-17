// codechi:test zit
//! chained_status: an exit code is passed on; a signal or no code at all is a failure naming the hook's path.

use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::ExitStatus;

use super::chained_status;
use crate::report::{ExitCode, Report};

fn failed(line: &str) -> Report {
    Report {
        verb: "guard-hook".to_string(),
        exit: ExitCode::Failure,
        outcome: "failed".to_string(),
        lines: vec![line.to_string()],
        owner: None,
        next: "repeat the same command".to_string(),
        fields: Vec::new(),
    }
}

#[test]
fn codes_pass_and_signals_or_no_code_fail() {
    // Raw wait statuses: exit code N is N << 8, a signal is its number, a stopped child is 0x7f | signal << 8.
    let rows: [(&str, i32, Result<i32, Report>); 5] = [
        ("exit 0", 0, Ok(0)),
        ("exit 7", 7 << 8, Ok(7)),
        ("exit 255", 255 << 8, Ok(255)),
        ("killed by 9", 9, Err(failed("the repository's own hook /r/own-hooks/post-commit was killed by signal 9"))),
        (
            "stopped",
            0x137f,
            Err(failed("the repository's own hook /r/own-hooks/post-commit ended with no exit code")),
        ),
    ];
    for (case, raw, expected) in rows {
        let got = chained_status(Path::new("/r/own-hooks/post-commit"), ExitStatus::from_raw(raw));
        assert_eq!(got, expected, "{case}");
    }
}
