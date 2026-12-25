use wuji_types::{SetAsideSwept, SweepBuildOutcome, SweptRefs};

use super::sweep_report;
use verbs::report::Report;

pub fn sweep_unreleased_report(swept: &SweptRefs, build: Option<&SweepBuildOutcome>, release: Report) -> Report {
    let mut swept_report = sweep_report(swept, build, &SetAsideSwept::default());
    swept_report.lines.extend(release.lines);
    swept_report.fields.extend(release.fields);
    let repeats_sweep = release.next.starts_with("repeat the same command") || release.next.contains("ccwuji sweep");
    Report {
        verb: "sweep".to_string(),
        exit: release.exit,
        outcome: release.outcome,
        lines: swept_report.lines,
        owner: release.owner,
        next: if repeats_sweep { release.next } else { format!("{}, then ccwuji sweep", release.next) },
        fields: swept_report.fields,
    }
}
