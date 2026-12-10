//! The report of a `ccwuji sweep` whose locked part finished but whose folders lock release failed.

use folders::{SetAsideSwept, SweepBuildOutcome, SweptRefs};

use super::sweep_report;
use crate::report::Report;

/// sweep_report's lines for `swept` and `build` with nothing set aside (sweep_set_aside did not run: the verb may
/// still hold the lock), then `release`'s lines. Fields: sweep_report's, in its order, with set_aside and
/// set_aside_left the spec's lists, empty since sweep_set_aside did not run, then `release`'s. Verb "sweep";
/// exit, outcome and owner are `release`'s. Next is `release`'s, followed by ", then ccwuji sweep" unless it already
/// repeats sweep (starts with "repeat the same command", which repeats this sweep, or names "ccwuji sweep"): the
/// next sweep deletes the folders set aside (SPEC-cli 05).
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
