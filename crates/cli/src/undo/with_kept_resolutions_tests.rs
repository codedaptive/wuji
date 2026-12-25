// codechi:test zit
//! with_kept_resolutions: an undo's report gains one line per kept remembered resolution, in order, after its own
//! lines; exit, outcome, next, owner and fields stay as they were.

use super::with_kept_resolutions;
use verbs::report::{ExitCode, OutValue, Report};

fn report(lines: &[&str]) -> Report {
    Report {
        verb: "undo".to_string(),
        exit: ExitCode::Done,
        outcome: "undone".to_string(),
        lines: lines.iter().map(ToString::to_string).collect(),
        owner: Some("a/r1".to_string()),
        next: "ccwuji status".to_string(),
        fields: vec![("undone_op".to_string(), OutValue::Text("op-7".to_string()))],
    }
}

#[test]
fn each_kept_key_adds_one_line_in_order() {
    let own = "op op-7 was undone by op op-12";
    let rows: [(&str, &[&str], Vec<&str>); 2] = [
        ("no keys", &[], vec![own]),
        (
            "two keys",
            &["aaa-bbb-ccc", "ddd-eee-fff"],
            vec![
                own,
                "remembered resolution aaa-bbb-ccc was changed since, so it is kept",
                "remembered resolution ddd-eee-fff was changed since, so it is kept",
            ],
        ),
    ];
    for (name, keys, lines) in rows {
        let kept: Vec<String> = keys.iter().map(ToString::to_string).collect();
        assert_eq!(with_kept_resolutions(report(&[own]), &kept), report(&lines), "{name}");
    }
}
