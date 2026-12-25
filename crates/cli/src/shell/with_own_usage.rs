use std::path::Path;

use verbs::args::{find_verb, own_usage_report, VerbKind};
use verbs::context::{ContextError, FolderContext};
use verbs::report::{ExitCode, Report};
use wuji_types::ListedRecord;

pub(crate) fn with_own_usage(
    report: Report,
    cwd: &Path,
    read_folder: &dyn Fn(&Path) -> Result<FolderContext, ContextError>,
) -> Report {
    let runs_in_a_checkout =
        find_verb(&report.verb).is_some_and(|verb| verb.kind == VerbKind::Agent || verb.name == "snapshot");
    if report.exit != ExitCode::Usage || !runs_in_a_checkout {
        return report;
    }
    match read_folder(cwd) {
        Ok(FolderContext { record: ListedRecord::Checkout(_), .. }) => own_usage_report(report),
        _ => report,
    }
}
