// codechi:test rit
//! sweep_report: exit 0; "swept" naming each deleted ref, each gone folder torn down, each removed build dir and the
//! bytes freed, or "nothing-to-sweep"; each unreachable folder named with its why and the next to reach its volume,
//! never counted as swept; without --idle-days (build None) it says the build dirs were not swept; each set-aside
//! folder deleted named and counted as swept, each left named with its why and counted as nothing; with nothing
//! held, JSON held is empty (sweep_report_held_tests covers held folders).

use std::path::PathBuf;

use wuji_types::{SetAsideLeft, SetAsideSwept, SweepBuildOutcome, SweptRefs, UnreachableFolder};

use super::sweep_report;
use verbs::report::{ExitCode, OutValue, Report};

const DELETED: [&str; 2] = ["refs/wuji/replayed/gone/abc", "refs/t3/old"];
const WHY: &str = "/v is on volume 9, the record names 7";
const REACH: &str = "reach the volume each was on, then sweep again";
const LEFT_WHY: &str = "Permission denied (os error 13)";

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
        held: Vec::new(),
    }
}

fn path_why(path: &str, why: &str) -> OutValue {
    OutValue::Object(vec![
        ("path".to_string(), OutValue::Text(path.to_string())),
        ("why".to_string(), OutValue::Text(why.to_string())),
    ])
}

/// The report expected: `fields` holds gone, unreachable (each with WHY), held (empty), removed, freed_bytes, set_aside and
/// set_aside_left (each with LEFT_WHY) after deleted.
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
    set_aside: &[&str],
    set_aside_left: &[&str],
) -> Report {
    let unreachable = unreachable.iter().map(|path| path_why(path, WHY)).collect();
    let set_aside_left = set_aside_left.iter().map(|path| path_why(path, LEFT_WHY)).collect();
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
            ("held".to_string(), OutValue::List(vec![])),
            ("removed".to_string(), texts(removed)),
            ("freed_bytes".to_string(), freed),
            ("set_aside".to_string(), texts(set_aside)),
            ("set_aside_left".to_string(), OutValue::List(set_aside_left)),
        ],
    }
}

#[test]
fn sweep_report_cases() {
    let build = SweepBuildOutcome { removed: vec![PathBuf::from("/w/fix-1/target")], freed_bytes: 2048 };
    let empty_build = SweepBuildOutcome { removed: Vec::new(), freed_bytes: 0 };
    let unreachable_line = format!("left unreachable folder /v/fix: {WHY}");
    let none = SetAsideSwept::default();
    let deleted_set_aside = SetAsideSwept { deleted: vec![PathBuf::from("/s/fix-1")], left: Vec::new() };
    let left_set_aside = SetAsideSwept {
        deleted: Vec::new(),
        left: vec![SetAsideLeft { path: PathBuf::from("/s/fix-2"), why: LEFT_WHY.to_string() }],
    };
    let left_line = format!("left files set aside at /s/fix-2: {LEFT_WHY}");
    let rows: Vec<(&str, SweptRefs, Option<&SweepBuildOutcome>, &SetAsideSwept, Report)> = vec![
        (
            "deleted refs and a build outcome are each named",
            swept(&DELETED, &[], &[]),
            Some(&build),
            &none,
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
                &[],
                &[],
            ),
        ),
        (
            "nothing swept is nothing to sweep",
            swept(&[], &[], &[]),
            Some(&empty_build),
            &none,
            report(
                "nothing-to-sweep",
                &["nothing to sweep", "freed 0 bytes of build dirs"],
                "nothing to do",
                &[],
                &[],
                &[],
                &[],
                OutValue::Number(0),
                &[],
                &[],
            ),
        ),
        (
            "without idle days the build dirs are not swept",
            swept(&DELETED, &[], &[]),
            None,
            &none,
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
                &[],
                &[],
            ),
        ),
        (
            "no refs and no idle days is nothing to sweep",
            swept(&[], &[], &[]),
            None,
            &none,
            report(
                "nothing-to-sweep",
                &["nothing to sweep", "build dirs not swept: no --idle-days"],
                "nothing to do",
                &[],
                &[],
                &[],
                &[],
                OutValue::Null,
                &[],
                &[],
            ),
        ),
        (
            "a gone folder torn down is swept and an unreachable one left with its why",
            swept(&[], &["/w/gone"], &["/v/fix"]),
            None,
            &none,
            report(
                "swept",
                &["tore down gone folder /w/gone", &unreachable_line, "build dirs not swept: no --idle-days"],
                REACH,
                &[],
                &["/w/gone"],
                &["/v/fix"],
                &[],
                OutValue::Null,
                &[],
                &[],
            ),
        ),
        (
            "only an unreachable folder left is nothing to sweep, with the next to reach it",
            swept(&[], &[], &["/v/fix"]),
            None,
            &none,
            report(
                "nothing-to-sweep",
                &[&unreachable_line, "nothing to sweep", "build dirs not swept: no --idle-days"],
                REACH,
                &[],
                &[],
                &["/v/fix"],
                &[],
                OutValue::Null,
                &[],
                &[],
            ),
        ),
        (
            "a set-aside folder deleted is swept, named after the build dir lines",
            swept(&[], &[], &[]),
            Some(&build),
            &deleted_set_aside,
            report(
                "swept",
                &[
                    "removed build dir /w/fix-1/target",
                    "deleted files set aside at /s/fix-1",
                    "freed 2048 bytes of build dirs",
                ],
                "nothing to do",
                &[],
                &[],
                &[],
                &["/w/fix-1/target"],
                OutValue::Number(2048),
                &["/s/fix-1"],
                &[],
            ),
        ),
        (
            "only a set-aside folder left is nothing to sweep, named with its why",
            swept(&[], &[], &[]),
            None,
            &left_set_aside,
            report(
                "nothing-to-sweep",
                &[&left_line, "nothing to sweep", "build dirs not swept: no --idle-days"],
                "nothing to do",
                &[],
                &[],
                &[],
                &[],
                OutValue::Null,
                &[],
                &["/s/fix-2"],
            ),
        ),
    ];
    for (case, swept, build, set_aside, expected) in rows {
        assert_eq!(sweep_report(&swept, build, set_aside), expected, "{case}");
    }
}
