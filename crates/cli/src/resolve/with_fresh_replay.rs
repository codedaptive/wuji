use std::path::{Path, PathBuf};

use verbs::report::Report;
use wuji_types::Oid;

use crate::join::fresh_replay;

pub(crate) fn with_fresh_replay(report: Report, tip: &Oid, files: &[PathBuf], state: &Path, then: &str) -> Report {
    let (next, field) = fresh_replay(tip, Some((files, state)), then);
    let fields = report.fields.into_iter().filter(|(name, _)| name != "fresh_replay").chain([field]).collect();
    Report { next, fields, ..report }
}
