use wuji_types::{FolderError, SetAsideLeft};

use super::{set_aside_line, unreachable_folder};
use verbs::folder::partly_removed_report;
use verbs::lock::folder_lock_fault_after;
use verbs::report::{ExitCode, Report};

pub fn folders_refused_report(error: &FolderError, hooks: usize, left: Option<&[SetAsideLeft]>) -> Report {
    let guard = format!("removed the guard's {hooks} hooks");
    let not_swept = left.is_none().then(|| "the set-aside folders were not swept: a git run failed".to_string());
    if let FolderError::FolderUnreachable { path, why } = error {
        let finding = unreachable_folder(path, why);
        return Report {
            verb: "uninit".into(),
            exit: ExitCode::Refused,
            outcome: "refused".into(),
            lines: [Some(finding.line), not_swept, Some(hooks_line(&guard))].into_iter().flatten().collect(),
            owner: None,
            next: finding.next,
            fields: Vec::new(),
        };
    }
    let aside_lines = left.into_iter().flatten().map(set_aside_line).chain(not_swept);
    if let Some(fault) = folder_lock_fault_after("uninit", error) {
        let mut lines = vec![hooks_line(&guard)];
        lines.extend(fault.lines);
        lines.extend(aside_lines);
        return Report { lines, ..fault };
    }
    let kept = format!("{guard}; the branches, refs and state are kept");
    if let FolderError::PartlyRemoved { path, .. } = error {
        let report = partly_removed_report("uninit", error, path);
        let mut lines = vec![kept];
        lines.extend(aside_lines);
        lines.extend(report.lines);
        return Report { lines, ..report };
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
    report.lines.extend(aside_lines);
    report.lines.push(kept);
    report
}

fn hooks_line(guard: &str) -> String {
    format!("{guard}; nothing else changed")
}
