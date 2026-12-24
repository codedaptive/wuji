// codechi:test zut
use super::request_taken_commits;
use crate::squash_part::ZoneCommit;
use wuji_types::Oid;

fn oid(digit: char) -> Oid {
    Oid::parse(&digit.to_string().repeat(40)).unwrap()
}

fn zone(digit: char, request: Option<&str>, merge: bool) -> ZoneCommit {
    ZoneCommit { commit: oid(digit), request: request.map(str::to_string), merge }
}

#[test]
fn request_taken_commits_takes_joined_then_own() {
    let rows = [
        (
            "joined only",
            vec![zone('1', Some("docs"), false), zone('2', Some("other"), false), zone('3', Some("docs"), false)],
            vec![],
            Ok(vec![oid('1'), oid('3')]),
        ),
        (
            "unjoined only",
            vec![zone('2', Some("other"), false), zone('4', None, false)],
            vec![(oid('5'), false), (oid('6'), false)],
            Ok(vec![oid('5'), oid('6')]),
        ),
        (
            "both, joined first",
            vec![zone('1', Some("docs"), false), zone('2', Some("other"), false)],
            vec![(oid('5'), false)],
            Ok(vec![oid('1'), oid('5')]),
        ),
        (
            "a merge among the joined",
            vec![zone('1', Some("docs"), false), zone('7', Some("docs"), true)],
            vec![(oid('8'), true)],
            Err(oid('7')),
        ),
        (
            "a merge among the own",
            vec![zone('1', Some("docs"), false)],
            vec![(oid('5'), false), (oid('8'), true)],
            Err(oid('8')),
        ),
        (
            "a merge of another request is not taken",
            vec![zone('7', Some("other"), true), zone('1', Some("docs"), false)],
            vec![],
            Ok(vec![oid('1')]),
        ),
        ("none taken", vec![zone('2', Some("other"), false)], vec![], Ok(vec![])),
    ];
    for (name, zone_commits, own, expected) in rows {
        assert_eq!(request_taken_commits(&zone_commits, "docs", &own), expected, "{name}");
    }
}
