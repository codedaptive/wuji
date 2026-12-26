use std::path::Path;

use crate::help::scan_help_words;
use verbs::args::{find_verb, own_usage_report, split_usage_forms, VerbKind};
use verbs::context::{ContextError, FolderContext};
use verbs::report::{ExitCode, Report};
use wuji_types::ListedRecord;

pub(crate) fn with_own_usage(
    report: Report,
    argv: &[String],
    cwd: &Path,
    read_folder: &dyn Fn(&Path) -> Result<FolderContext, ContextError>,
) -> Report {
    if report.exit != ExitCode::Usage {
        return report;
    }
    let in_checkout = || matches!(read_folder(cwd), Ok(FolderContext { record: ListedRecord::Checkout(_), .. }));
    if report.verb == "folder" && report.outcome == "usage" {
        let sub = scan_help_words(argv).words.get(1).copied().or_else(|| first_after_separator(argv));
        return match sub {
            Some(sub @ ("new" | "remove" | "widen" | "narrow")) if in_checkout() => folder_usage(report, sub),
            _ => report,
        };
    }
    let runs_in_a_checkout =
        find_verb(&report.verb).is_some_and(|verb| verb.kind == VerbKind::Agent || verb.name == "snapshot");
    if runs_in_a_checkout && in_checkout() {
        own_usage_report(report)
    } else {
        report
    }
}

fn folder_usage(report: Report, sub: &str) -> Report {
    let prefix = format!("ccwuji folder {sub} ");
    let mut own = own_usage_report(report);
    own.next = split_usage_forms(&own.next)
        .into_iter()
        .filter(|form| form.starts_with(&prefix))
        .collect::<Vec<_>>()
        .join("\n");
    own
}

fn first_after_separator(argv: &[String]) -> Option<&str> {
    let mut words = argv.iter().map(String::as_str);
    while let Some(word) = words.next() {
        match word {
            "--" => return words.next(),
            "--key" | "--actor" => {
                words.next();
            }
            _ => {}
        }
    }
    None
}
