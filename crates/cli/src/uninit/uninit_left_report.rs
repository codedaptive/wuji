use std::path::PathBuf;

use crate::report::{ExitCode, Report};

pub fn uninit_left_report(mut before: Vec<String>, left: &[PathBuf]) -> Report {
    before.extend(left.iter().map(|path| format!("{} is left in Wuji's state", path.display())));
    Report {
        verb: "uninit".into(),
        exit: ExitCode::Failure,
        outcome: "failed".into(),
        lines: before,
        owner: None,
        next: "repeat the same command".into(),
        fields: vec![],
    }
}
