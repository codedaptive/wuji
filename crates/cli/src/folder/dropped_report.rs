//! The report of a `ccwuji folder drop` that dropped every attempt, or found none left.

use std::path::PathBuf;

use super::with_remade_lines;
use crate::report::{ExitCode, OutValue, Report};

pub fn dropped_report(dropped: &[u32], remade: &[PathBuf]) -> Report {
    let numbers: Vec<String> = dropped.iter().map(u32::to_string).collect();
    let lines = vec![if dropped.is_empty() {
        "no attempt was left to drop".to_string()
    } else {
        let numbers = numbers.join(", ");
        format!("dropped attempts {numbers}: their folders and try branches are gone, their trysnap refs kept")
    }];
    let report = Report {
        verb: "folder".to_string(),
        exit: ExitCode::Done,
        outcome: if dropped.is_empty() { "already-done" } else { "dropped" }.to_string(),
        lines,
        owner: None,
        next: "go on with the request in its own folder".to_string(),
        fields: vec![
            ("dropped".to_string(), OutValue::Raw(numbers)),
            ("remade".to_string(), OutValue::Texts(remade.iter().map(|path| path.display().to_string()).collect())),
        ],
    };
    with_remade_lines(report, remade)
}
