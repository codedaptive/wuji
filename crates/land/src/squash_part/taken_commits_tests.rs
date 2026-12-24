// codechi:test zut
use super::{taken_commits, ZoneCommit};
use crate::SquashPart;
use wuji_types::Oid;

fn oid(hex: &str) -> Oid { Oid::parse(hex).unwrap() }

#[test]
fn taken_commits_selects_the_named_part() {
    let commits = [
        ZoneCommit { commit: oid("1111111111111111111111111111111111111111"), request: Some("one".into()), merge: false },
        ZoneCommit { commit: oid("2222222222222222222222222222222222222222"), request: Some("held".into()), merge: false },
        ZoneCommit { commit: oid("3333333333333333333333333333333333333333"), request: None, merge: false },
        ZoneCommit { commit: oid("4444444444444444444444444444444444444444"), request: Some("fix".into()), merge: false },
    ];
    let rows = [
        ("without middle", SquashPart::Without { requests: vec!["held".into()] }, None, Ok(vec![true, false, true, true])),
        ("without multiple", SquashPart::Without { requests: vec!["held".into(), "fix".into()] }, None, Ok(vec![true, false, true, false])),
        ("without missing in requested order", SquashPart::Without { requests: vec!["held".into(), "missing".into(), "other".into()] }, None, Err("missing".into())),
        ("fix with middle source", SquashPart::Fix { request: "fix".into() }, Some(oid("2222222222222222222222222222222222222222")), Ok(vec![true, true, false, true])),
        ("fix source at base", SquashPart::Fix { request: "fix".into() }, Some(oid("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")), Ok(vec![false, false, false, true])),
        ("fix no source in commits", SquashPart::Fix { request: "fix".into() }, None, Ok(vec![false, false, false, true])),
        ("fix missing", SquashPart::Fix { request: "missing".into() }, Some(oid("2222222222222222222222222222222222222222")), Err("missing".into())),
    ];
    for (name, part, held, expected) in rows {
        assert_eq!(taken_commits(&commits, &part, held.as_ref()), expected, "{name}");
    }
}
