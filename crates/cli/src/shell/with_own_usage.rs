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
    if report.verb == "folder" && report.outcome == "usage" {
        return folder_usage(report, argv);
    }
    let runs_in_a_checkout =
        find_verb(&report.verb).is_some_and(|verb| verb.kind == VerbKind::Agent || verb.name == "snapshot");
    if !runs_in_a_checkout {
        return report;
    }
    match read_folder(cwd) {
        Ok(FolderContext { record: ListedRecord::Checkout(_), .. }) => own_usage_report(report),
        _ => report,
    }
}

fn folder_usage(report: Report, argv: &[String]) -> Report {
    let sub = scan_help_words(argv).words.get(1).copied().or_else(|| first_after_separator(argv));
    let Some(sub @ ("new" | "remove" | "widen" | "narrow")) = sub else {
        return report;
    };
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
