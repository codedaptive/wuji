use folders::{FolderError, SetAsideLeft};

use super::{set_aside_line, unreachable_folder};
use crate::lock::folder_lock_fault_after;
use crate::report::{ExitCode, Report};

pub fn folders_refused_report(error: &FolderError, hooks: usize, left: &[SetAsideLeft]) -> Report {
    let guard = format!("removed the guard's {hooks} hooks");
    if let FolderError::FolderUnreachable { path, why } = error {
        let finding = unreachable_folder(path, why);
        return Report {
            verb: "uninit".into(),
            exit: ExitCode::Refused,
            outcome: "refused".into(),
            lines: vec![finding.line, hooks_line(&guard)],
            owner: None,
            next: finding.next,
            fields: Vec::new(),
        };
    }
    if let Some(fault) = folder_lock_fault_after("uninit", error) {
        let mut lines = vec![hooks_line(&guard)];
        lines.extend(fault.lines);
        lines.extend(left.iter().map(set_aside_line));
        return Report { lines, ..fault };
    }
    let mut report = Report {
        verb: "uninit".into(),
        exit: ExitCode::Failure,
        outcome: "failed".into(),
        lines: vec![format!("a folder was not removed: {error}")],
        owner: None,
        next: "fix what it names, then ccwuji uninit again".into(),
        fields: Vec::new(),
    };
    report.lines.extend(left.iter().map(set_aside_line));
    report.lines.push(format!("{guard}; the branches, refs and state are kept"));
    report
}

fn hooks_line(guard: &str) -> String {
    format!("{guard}; nothing else changed")
}
