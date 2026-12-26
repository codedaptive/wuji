// codechi:test rit
//! with_set_aside_left: one line per folder left, next `ccwuji sweep` when any is (a report that is not Done keeps its
//! own next with `, then ccwuji sweep` after it), exit and outcome unchanged, and the set_aside_left field as an
//! object or null (remove) or a list (keep, drop).

use std::path::PathBuf;

use wuji_types::SetAsideLeft;

use super::with_set_aside_left;
use verbs::report::{ExitCode, OutValue, Report};

fn removed() -> Report {
    Report {
        verb: "folder".to_string(),
        exit: ExitCode::Done,
        outcome: "removed".to_string(),
        lines: vec!["removed it".to_string()],
        owner: None,
        next: "nothing more for this request".to_string(),
        fields: vec![("presence".to_string(), OutValue::Text("present".to_string()))],
    }
}

fn object(path: &str, why: &str) -> OutValue {
    OutValue::Object(vec![
        ("path".to_string(), OutValue::Text(path.to_string())),
        ("why".to_string(), OutValue::Text(why.to_string())),
    ])
}

#[test]
fn left_folders_are_lines_next_sweep_and_the_field() {
    let one = SetAsideLeft { path: PathBuf::from("/w/.req.wuji-set-aside.1"), why: "permission denied".to_string() };
    let two = SetAsideLeft { path: PathBuf::from("/w/.try-2.wuji-set-aside.2"), why: "busy".to_string() };
    let line_one = "its files set aside at /w/.req.wuji-set-aside.1 were not all deleted: permission denied";
    let line_two = "its files set aside at /w/.try-2.wuji-set-aside.2 were not all deleted: busy";
    let rows = [
        ("none as object", vec![], false, vec![], "nothing more for this request", OutValue::Null),
        (
            "one as object",
            vec![one.clone()],
            false,
            vec![line_one],
            "ccwuji sweep",
            object("/w/.req.wuji-set-aside.1", "permission denied"),
        ),
        ("none as list", vec![], true, vec![], "nothing more for this request", OutValue::List(vec![])),
        (
            "two as list",
            vec![one, two],
            true,
            vec![line_one, line_two],
            "ccwuji sweep",
            OutValue::List(vec![
                object("/w/.req.wuji-set-aside.1", "permission denied"),
                object("/w/.try-2.wuji-set-aside.2", "busy"),
            ]),
        ),
    ];
    for (name, left, as_list, added, next, field) in rows {
        let report = with_set_aside_left(removed(), &left, as_list);
        let mut lines = vec!["removed it".to_string()];
        lines.extend(added.iter().map(|line| line.to_string()));
        assert_eq!((report.exit, report.outcome.as_str()), (ExitCode::Done, "removed"), "{name}");
        assert_eq!(report.lines, lines, "{name}");
        assert_eq!(report.next, next, "{name}");
        assert_eq!(
            report.fields,
            vec![
                ("presence".to_string(), OutValue::Text("present".to_string())),
                ("set_aside_left".to_string(), field),
            ],
            "{name}"
        );
    }
}

#[test]
fn a_refusal_with_one_left_keeps_its_next_then_sweep() {
    let refused = Report {
        verb: "folder".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec!["the request folder could not move".to_string()],
        owner: Some("this request's folder".to_string()),
        next: "move those files out of the way, then ccwuji folder keep 2".to_string(),
        fields: Vec::new(),
    };
    let one = SetAsideLeft { path: PathBuf::from("/w/.try-1.wuji-set-aside.1"), why: "busy".to_string() };
    let report = with_set_aside_left(refused, &[one], true);
    assert_eq!(
        report,
        Report {
            verb: "folder".to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: vec![
                "the request folder could not move".to_string(),
                "its files set aside at /w/.try-1.wuji-set-aside.1 were not all deleted: busy".to_string(),
            ],
            owner: Some("this request's folder".to_string()),
            next: "move those files out of the way, then ccwuji folder keep 2, then ccwuji sweep".to_string(),
            fields: vec![(
                "set_aside_left".to_string(),
                OutValue::List(vec![object("/w/.try-1.wuji-set-aside.1", "busy")]),
            )],
        }
    );
}
