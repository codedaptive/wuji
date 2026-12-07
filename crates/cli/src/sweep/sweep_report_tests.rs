//! sweep_report: exit 0; "swept" naming each deleted ref, each gone folder torn down, each removed build dir and the
//! bytes freed, or "nothing-to-sweep"; each unreachable folder named with its why and the next to reach its volume,
//! never counted as swept; without --idle-days (build None) it says the build dirs were not swept.

use std::path::PathBuf;

use folders::{SweepBuildOutcome, SweptRefs, UnreachableFolder};

use super::sweep_report;
use crate::report::{ExitCode, OutValue, Report};

const DELETED: [&str; 2] = ["refs/wuji/replayed/gone/abc", "refs/t3/old"];
const WHY: &str = "/v is on volume 9, the record names 7";
const REACH: &str = "reach the volume each was on, then sweep again";

fn texts(items: &[&str]) -> OutValue {
    OutValue::Texts(items.iter().map(ToString::to_string).collect())
}

fn swept(deleted: &[&str], gone: &[&str], unreachable: &[&str]) -> SweptRefs {
    SweptRefs {
        deleted: deleted.iter().map(ToString::to_string).collect(),
        gone: gone.iter().map(PathBuf::from).collect(),
        unreachable: unreachable
            .iter()
            .map(|path| UnreachableFolder { path: PathBuf::from(path), why: WHY.to_string() })
            .collect(),
    }
}

/// The report expected: `fields` holds gone, unreachable (each with WHY), removed and freed_bytes after deleted.
#[allow(clippy::too_many_arguments)]
fn report(
    outcome: &str,
    lines: &[&str],
    next: &str,
    deleted: &[&str],
    gone: &[&str],
    unreachable: &[&str],
    removed: &[&str],
    freed: OutValue,
) -> Report {
    let unreachable = unreachable
        .iter()
        .map(|path| {
            OutValue::Object(vec![
                ("path".to_string(), OutValue::Text(path.to_string())),
                ("why".to_string(), OutValue::Text(WHY.to_string())),
            ])
        })
        .collect();
    Report {
        verb: "sweep".to_string(),
        exit: ExitCode::Done,
        outcome: outcome.to_string(),
        lines: lines.iter().map(ToString::to_string).collect(),
        owner: None,
        next: next.to_string(),
        fields: vec![
            ("deleted".to_string(), texts(deleted)),
            ("gone".to_string(), texts(gone)),
            ("unreachable".to_string(), OutValue::List(unreachable)),
            ("removed".to_string(), texts(removed)),
            ("freed_bytes".to_string(), freed),
        ],
    }
}

#[test]
fn sweep_report_cases() {
    let build = SweepBuildOutcome { removed: vec![PathBuf::from("/w/fix-1/target")], freed_bytes: 2048 };
    let empty_build = SweepBuildOutcome { removed: Vec::new(), freed_bytes: 0 };
    let unreachable_line = format!("left unreachable folder /v/fix: {WHY}");
    let rows: Vec<(&str, SweptRefs, Option<&SweepBuildOutcome>, Report)> = vec![
        (
            "deleted refs and a build outcome are each named",
            swept(&DELETED, &[], &[]),
            Some(&build),
            report(
                "swept",
                &[
                    "deleted refs/wuji/replayed/gone/abc",
                    "deleted refs/t3/old",
                    "removed build dir /w/fix-1/target",
                    "freed 2048 bytes of build dirs",
                ],
                "nothing to do",
                &DELETED,
                &[],
                &[],
                &["/w/fix-1/target"],
                OutValue::Number(2048),
            ),
        ),
        (
            "nothing swept is nothing to sweep",
            swept(&[], &[], &[]),
            Some(&empty_build),
            report(
                "nothing-to-sweep",
                &["nothing to sweep", "freed 0 bytes of build dirs"],
                "nothing to do",
                &[],
                &[],
                &[],
                &[],
                OutValue::Number(0),
            ),
        ),
        (
            "without idle days the build dirs are not swept",
            swept(&DELETED, &[], &[]),
            None,
            report(
                "swept",
                &[
                    "deleted refs/wuji/replayed/gone/abc",
                    "deleted refs/t3/old",
                    "build dirs not swept: no --idle-days",
                ],
                "nothing to do",
                &DELETED,
                &[],
                &[],
                &[],
                OutValue::Null,
            ),
        ),
        (
            "no refs and no idle days is nothing to sweep",
            swept(&[], &[], &[]),
            None,
            report(
                "nothing-to-sweep",
                &["nothing to sweep", "build dirs not swept: no --idle-days"],
                "nothing to do",
                &[],
                &[],
                &[],
                &[],
                OutValue::Null,
            ),
        ),
        (
            "a gone folder torn down is swept and an unreachable one left with its why",
            swept(&[], &["/w/gone"], &["/v/fix"]),
            None,
            report(
                "swept",
                &["tore down gone folder /w/gone", &unreachable_line, "build dirs not swept: no --idle-days"],
                REACH,
                &[],
                &["/w/gone"],
                &["/v/fix"],
                &[],
                OutValue::Null,
            ),
        ),
        (
            "only an unreachable folder left is nothing to sweep, with the next to reach it",
            swept(&[], &[], &["/v/fix"]),
            None,
            report(
                "nothing-to-sweep",
                &[&unreachable_line, "nothing to sweep", "build dirs not swept: no --idle-days"],
                REACH,
                &[],
                &[],
                &["/v/fix"],
                &[],
                OutValue::Null,
            ),
        ),
    ];
    for (case, swept, build, expected) in rows {
        assert_eq!(sweep_report(&swept, build), expected, "{case}");
    }
}
