use std::path::Path;

use wuji_types::AttemptsStopped;

use super::{folder_error_report, folder_refusal_outcome, with_checkout_lines};
use verbs::report::{failure_report, rescoped_lines, ExitCode, OutValue, Report};

pub(crate) fn attempts_stopped_report(dir: &Path, n: u32, stopped: &AttemptsStopped) -> Report {
    let refusal = stopped.refusal.as_ref();
    let made = stopped.made;
    let mut base = match (refusal, stopped.checkouts.first()) {
        (Some(error), _) => folder_error_report("attempts", error),
        (None, Some((_, error))) => {
            let first = folder_error_report("attempts", error);
            let outcome = folder_refusal_outcome(error);
            Report {
                verb: "folder".into(),
                exit: if outcome == "failed" { ExitCode::Failure } else { ExitCode::Refused },
                outcome: outcome.into(),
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
        base.lines = rescoped_lines(base.lines, None);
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
