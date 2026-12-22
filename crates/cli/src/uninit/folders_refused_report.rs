use folders::{FolderError, SetAsideLeft};

use super::{set_aside_line, unreachable_folder};
use crate::report::{ExitCode, Report};

pub fn folders_refused_report(error: &FolderError, hooks: usize, left: &[SetAsideLeft]) -> Report {
    let guard = format!("removed the guard's {hooks} hooks");
    if let FolderError::FolderUnreachable { path, why } = error {
        let finding = unreachable_folder(path, why);
        return Report {
            verb: "uninit".into(),
            exit: ExitCode::Refused,
            outcome: "refused".into(),
            lines: vec![finding.line, format!("{guard}; nothing else changed")],
            owner: None,
            next: finding.next,
            fields: Vec::new(),
        };
    }
    let mut report = crate::lock::folder_lock_fault("uninit", error).unwrap_or_else(|| Report {
        verb: "uninit".into(),
        exit: ExitCode::Failure,
        outcome: "failed".into(),
        lines: vec![format!("a folder was not removed: {error}")],
        owner: None,
        next: "fix what it names, then ccwuji uninit again".into(),
        fields: Vec::new(),
    });
    report.lines.extend(left.iter().map(set_aside_line));
    report.lines.push(format!("{guard}; the branches, refs and state are kept"));
    report
}
