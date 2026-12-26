use std::path::Path;

use wuji_types::AttemptsStopped;

use super::with_checkout_lines;
use verbs::folder::folder_error_report;
use verbs::lock::folder_lock_fault_line;
use verbs::report::{failure_report, rescoped_lines, OutValue, Report};

pub(crate) fn attempts_stopped_report(dir: &Path, n: u32, stopped: &AttemptsStopped) -> Report {
    let refusal = stopped.refusal.as_ref();
    let made = stopped.made;
    let mut base = match (refusal, stopped.checkouts.first()) {
        (Some(error), _) => folder_error_report("attempts", error),
        (None, Some((_, error))) => Report { lines: Vec::new(), ..folder_error_report("attempts", error) },
        (None, None) => {
            return failure_report("folder", "ccwuji folder attempts: stopped with no refusal and no failed checkout");
        }
    };
    let mut errors = stopped.checkouts.iter().map(|(_, error)| error).chain(refusal);
    if errors.any(|error| folder_lock_fault_line(error).is_some()) {
        base.fields.clear();
    }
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
