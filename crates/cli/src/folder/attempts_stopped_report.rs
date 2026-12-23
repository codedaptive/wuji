use std::path::Path;

use folders::AttemptsStopped;

use super::{folder_error_report, with_checkout_lines};
use crate::report::{failure_report, ExitCode, OutValue, Report};

pub(crate) fn attempts_stopped_report(dir: &Path, n: u32, stopped: &AttemptsStopped) -> Report {
    let refusal = stopped.refusal.as_ref();
    let made = stopped.made;
    let mut base = match (refusal, stopped.checkouts.first()) {
        (Some(error), _) => folder_error_report("attempts", error),
        (None, Some((_, error))) => {
            let first = folder_error_report("attempts", error);
            Report {
                verb: "folder".into(),
                exit: ExitCode::Refused,
                outcome: "refused".into(),
                lines: Vec::new(),
                owner: first.owner,
                next: first.next,
                fields: Vec::new(),
            }
        }
        (None, None) => {
            return failure_report("folder", "ccwuji folder attempts: stopped with no refusal and no failed checkout");
        }
    };
    if made > 0 {
        strip_no_change_claims(&mut base.lines);
    }
    let mut report = with_checkout_lines(base, dir, refusal, &stopped.checkouts, made);
    if made > 0 {
        report.lines.insert(0, format!(
            "made {made} of {n} attempt folders under {} before the stop; they stand",
            dir.display()
        ));
        report.fields.push(("made".into(), OutValue::Number(u64::from(made))));
    }
    report
}

fn strip_no_change_claims(lines: &mut Vec<String>) {
    lines.retain_mut(|line| {
        if matches!(line.as_str(), "nothing ran" | "nothing changed") {
            return false;
        }
        if let Some(prefix) = line.strip_suffix("; nothing ran").or_else(|| line.strip_suffix("; nothing changed")) {
            line.truncate(prefix.len());
        }
        true
    });
}
