use std::path::PathBuf;

use crate::report::Report;

pub(crate) fn with_remade_lines(mut report: Report, remade: &[PathBuf]) -> Report {
    report.lines.splice(0..0, remade.iter().map(|path| format!("re-made the orphan attempt folder {}", path.display())));
    report
}
