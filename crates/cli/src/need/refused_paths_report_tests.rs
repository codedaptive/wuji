// codechi:test rit

use wuji_types::Oid;

use super::refused_paths_report;
use verbs::report::{ExitCode, Holder, OutValue, Report};

const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";
const BAD: &str = "sparse path \"../x\" has a \".\", \"..\" or empty component";
const DOT: &str = "need path \".\" is \".\", the whole tree: need adds a path inside the tree";
const MISSING: &str = "kit/nowhere is not in the repository at the folder's commit 0123456789abcdef0123456789abcdef01234567";

fn item(path: &str, why: &str) -> OutValue {
    OutValue::Object(vec![
        ("path".to_string(), OutValue::Text(path.to_string())),
        ("why".to_string(), OutValue::Text(why.to_string())),
    ])
}

fn expected(lines: &[&str], items: Vec<OutValue>) -> Report {
    Report {
        verb: "need".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: lines.iter().map(|line| line.to_string()).collect(),
        owner: Some("this request".to_string()),
        next: "ccwuji need with paths the repository holds at this folder's commit".to_string(),
        fields: vec![
            ("refused_paths".to_string(), OutValue::List(items)),
            ("commit".to_string(), OutValue::Text(COMMIT.to_string())),
        ],
    }
}

#[test]
fn each_refused_path_is_a_line_and_an_item_in_order() {
    let commit = Oid::parse(COMMIT).unwrap();
    let missing = || expected(&[MISSING, "nothing changed"], vec![item("kit/nowhere", MISSING)]);
    let rows: Vec<(Holder, Vec<(&str, &str)>, Report)> = vec![
        (
            Holder::Request,
            vec![("../x", BAD), (".", DOT), ("kit/nowhere", MISSING)],
            expected(
                &[BAD, DOT, MISSING, "nothing changed"],
                vec![item("../x", BAD), item(".", DOT), item("kit/nowhere", MISSING)],
            ),
        ),
        (Holder::Request, vec![("kit/nowhere", MISSING)], missing()),
        (
            Holder::Checkout,
            vec![("kit/nowhere", MISSING)],
            Report { owner: Some("this checkout".to_string()), ..missing() },
        ),
    ];
    for (holder, refused, want) in rows {
        let refused: Vec<(String, String)> =
            refused.iter().map(|(path, why)| (path.to_string(), why.to_string())).collect();
        assert_eq!(refused_paths_report(&refused, &commit, holder), want, "{holder:?} {refused:?}");
    }
}
