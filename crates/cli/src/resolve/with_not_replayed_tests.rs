// codechi:test zut
use verbs::report::{ExitCode, OutValue, Report};
use wuji_types::Oid;

use super::with_not_replayed;

type Row<'a> = (&'a str, &'a [&'a str], &'a [&'a str], Vec<(String, OutValue)>);

const FIRST: &str = "0123456789abcdef0123456789abcdef01234567";
const SECOND: &str = "fedcba9876543210fedcba9876543210fedcba98";

fn refused_move(lines: &[&str], fields: Vec<(String, OutValue)>) -> Report {
    Report {
        verb: "resolve".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: lines.iter().map(ToString::to_string).collect(),
        owner: Some("this request's folder".to_string()),
        next: "put those files back to the folder's version, then ccwuji join".to_string(),
        fields,
    }
}

#[test]
fn with_not_replayed_lists_the_commits_before_a_refused_moves_lines() {
    let kept = || ("kept".to_string(), OutValue::Bool(true));
    let ids = OutValue::Texts(vec![FIRST.to_string(), SECOND.to_string()]);
    let rows: [Row; 2] = [
        (
            "two commits",
            &[FIRST, SECOND],
            &[
                "0123456789ab not replayed: a bridge merge keeps it as a partner's commit",
                "fedcba987654 not replayed: a bridge merge keeps it as a partner's commit",
                "the snapshot ref moved",
                "the folder could not move",
            ],
            vec![kept(), ("not_replayed".to_string(), ids)],
        ),
        ("none", &[], &["the snapshot ref moved", "the folder could not move"], vec![kept()]),
    ];
    for (case, ids, lines, fields) in rows {
        let ids: Vec<Oid> = ids.iter().map(|hex| Oid::parse(hex).unwrap()).collect();
        let report = refused_move(&["the snapshot ref moved", "the folder could not move"], vec![kept()]);
        assert_eq!(with_not_replayed(report, &ids), refused_move(lines, fields), "{case}");
    }
}
