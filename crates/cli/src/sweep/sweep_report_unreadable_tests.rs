// codechi:test zut
use std::path::PathBuf;

use wuji_types::{HeldFolder, SetAsideSwept, SweepBuildOutcome, SweptRefs, UnreachableFolder};

use super::sweep_report;
use verbs::report::{ExitCode, OutValue, Report};

const DENIED: &str = "/w/locked: Permission denied (os error 13)";
const VOLUME: &str = "/v is on volume 9, the record names 7";
const WORK: &str = "its last snapshot holds work its branch lacks";

fn swept(unreachable: &[&str], held: &[&str]) -> SweptRefs {
    SweptRefs {
        deleted: Vec::new(),
        gone: Vec::new(),
        unreachable: unreachable
            .iter()
            .map(|path| UnreachableFolder { path: PathBuf::from(path), why: VOLUME.to_string() })
            .collect(),
        held: held.iter().map(|path| HeldFolder { path: PathBuf::from(path), why: WORK.to_string() }).collect(),
    }
}

fn build(removed: &[&str], freed_bytes: u64) -> SweepBuildOutcome {
    SweepBuildOutcome {
        removed: removed.iter().map(PathBuf::from).collect(),
        freed_bytes,
        unreadable: vec![(PathBuf::from("/w/locked"), DENIED.to_string())],
    }
}

fn path_whys(paths: &[&str], why: &str) -> OutValue {
    let object = |path: &&str| {
        OutValue::Object(vec![
            ("path".to_string(), OutValue::Text(path.to_string())),
            ("why".to_string(), OutValue::Text(why.to_string())),
        ])
    };
    OutValue::List(paths.iter().map(object).collect())
}

fn report(
    (outcome, lines, next): (&str, &[&str], &str),
    unreachable: &[&str],
    held: &[&str],
    removed: &[&str],
    freed: u64,
) -> Report {
    Report {
        verb: "sweep".to_string(),
        exit: ExitCode::Done,
        outcome: outcome.to_string(),
        lines: lines.iter().map(ToString::to_string).collect(),
        owner: None,
        next: next.to_string(),
        fields: vec![
            ("deleted".to_string(), OutValue::Texts(vec![])),
            ("gone".to_string(), OutValue::Texts(vec![])),
            ("unreachable".to_string(), path_whys(unreachable, VOLUME)),
            ("held".to_string(), path_whys(held, WORK)),
            ("removed".to_string(), OutValue::Texts(removed.iter().map(ToString::to_string).collect())),
            ("freed_bytes".to_string(), OutValue::Number(freed)),
            ("unreadable".to_string(), path_whys(&["/w/locked"], DENIED)),
            ("set_aside".to_string(), OutValue::Texts(vec![])),
            ("set_aside_left".to_string(), OutValue::List(vec![])),
        ],
    }
}

#[test]
fn sweep_report_unreadable_cases() {
    let rows: Vec<(&str, SweptRefs, SweepBuildOutcome, Report)> = vec![
        (
            "an unreadable folder beside a removed build dir is swept, named after the build dir line",
            swept(&[], &[]),
            build(&["/w/fix-1/target"], 2048),
            report(
                (
                    "swept",
                    &[
                        "removed build dir /w/fix-1/target",
                        "left unreadable folder /w/locked: /w/locked: Permission denied (os error 13)",
                        "freed 2048 bytes of build dirs",
                    ],
                    "make each readable by this user, then sweep again",
                ),
                &[],
                &[],
                &["/w/fix-1/target"],
                2048,
            ),
        ),
        (
            "only an unreadable folder is nothing to sweep",
            swept(&[], &[]),
            build(&[], 0),
            report(
                (
                    "nothing-to-sweep",
                    &[
                        "left unreadable folder /w/locked: /w/locked: Permission denied (os error 13)",
                        "nothing to sweep",
                        "freed 0 bytes of build dirs",
                    ],
                    "make each readable by this user, then sweep again",
                ),
                &[],
                &[],
                &[],
                0,
            ),
        ),
        (
            "unreachable and unreadable folders share one next",
            swept(&["/v/fix"], &[]),
            build(&[], 0),
            report(
                (
                    "nothing-to-sweep",
                    &[
                        "left unreachable folder /v/fix: /v is on volume 9, the record names 7",
                        "left unreadable folder /w/locked: /w/locked: Permission denied (os error 13)",
                        "nothing to sweep",
                        "freed 0 bytes of build dirs",
                    ],
                    "reach the volume each unreachable folder was on and make each unreadable one readable by this user, then sweep again",
                ),
                &["/v/fix"],
                &[],
                &[],
                0,
            ),
        ),
        (
            "an unreadable folder's next comes before a held folder's drop, the held line still printed",
            swept(&[], &["/w/held"]),
            build(&[], 0),
            report(
                (
                    "nothing-to-sweep",
                    &[
                        "left gone folder /w/held: its last snapshot holds work its branch lacks",
                        "left unreadable folder /w/locked: /w/locked: Permission denied (os error 13)",
                        "nothing to sweep",
                        "freed 0 bytes of build dirs",
                    ],
                    "make each readable by this user, then sweep again",
                ),
                &[],
                &["/w/held"],
                &[],
                0,
            ),
        ),
    ];
    for (case, swept, build, expected) in rows {
        assert_eq!(sweep_report(&swept, Some(&build), &SetAsideSwept::default()), expected, "{case}");
    }
}
