// codechi:test zit
//! need_report: one line per path in order (added or already needed), each followed by its gap line when outside
//! the work order; "needed" when any path was added, else "already-done"; exit 0 with paths [{path, added, gap}] and
//! the next step it is given.

use super::need_report;
use verbs::report::{ExitCode, OutValue, Report};

fn item(path: &str, added: bool, gap: bool) -> OutValue {
    OutValue::Object(vec![
        ("path".to_string(), OutValue::Text(path.to_string())),
        ("added".to_string(), OutValue::Bool(added)),
        ("gap".to_string(), OutValue::Bool(gap)),
    ])
}

fn expected(outcome: &str, lines: &[&str], items: Vec<OutValue>, next: &str) -> Report {
    Report {
        verb: "need".to_string(),
        exit: ExitCode::Done,
        outcome: outcome.to_string(),
        lines: lines.iter().map(|line| line.to_string()).collect(),
        owner: None,
        next: next.to_string(),
        fields: vec![("paths".to_string(), OutValue::List(items))],
    }
}

fn texts(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

/// paths, added, gaps, next, the report expected.
type Row = (&'static [&'static str], &'static [&'static str], &'static [&'static str], &'static str, Report);

#[test]
fn each_path_is_reported_added_or_already_needed_with_its_gap() {
    let rows: Vec<Row> = vec![
        (
            &["kit/b"],
            &["kit/b"],
            &[],
            "ccwuji join",
            expected("needed", &["added kit/b to this folder"], vec![item("kit/b", true, false)], "ccwuji join"),
        ),
        (
            &["kit/b"],
            &[],
            &["kit/b"],
            "nothing to do: the request is on the zone",
            expected(
                "already-done",
                &["kit/b was already needed by this folder", "kit/b is outside the work order: recorded as a gap"],
                vec![item("kit/b", false, true)],
                "nothing to do: the request is on the zone",
            ),
        ),
        (
            &["src", "src/file", "sub"],
            &["src/file", "sub"],
            &["sub"],
            "make your change, then ccwuji save",
            expected(
                "needed",
                &[
                    "src was already needed by this folder",
                    "added src/file to this folder",
                    "added sub to this folder",
                    "sub is outside the work order: recorded as a gap",
                ],
                vec![item("src", false, false), item("src/file", true, false), item("sub", true, true)],
                "make your change, then ccwuji save",
            ),
        ),
        (
            &["kit/a", "kit/b"],
            &[],
            &[],
            "ccwuji join",
            expected(
                "already-done",
                &["kit/a was already needed by this folder", "kit/b was already needed by this folder"],
                vec![item("kit/a", false, false), item("kit/b", false, false)],
                "ccwuji join",
            ),
        ),
    ];
    for (paths, added, gaps, next, want) in rows {
        assert_eq!(need_report(&texts(paths), &texts(added), &texts(gaps), next.to_string()), want, "{paths:?}");
    }
}
