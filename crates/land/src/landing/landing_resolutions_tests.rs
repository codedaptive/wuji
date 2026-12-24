// codechi:test zut

use super::{landing_resolutions, LandingMember, LandingState, Resolution};
use wuji_types::Oid;
use wuji_types::ChangeId;
use std::path::PathBuf;

const GITIO: &str = "zyxwvutsrqponmlkzyxwvutsrqponmlk";
const LAND: &str = "klmnopqrstuvwxyzklmnopqrstuvwxyz";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn member(id: &str, zone: &str, resolution: Option<&str>) -> LandingMember {
    LandingMember {
        change_id: ChangeId::parse(id).unwrap(),
        zone: zone.to_string(),
        request: None,
        squash: oid("2222222222222222222222222222222222222222"),
        integration: oid("3333333333333333333333333333333333333333"),
        resolution: resolution.map(|hex| Resolution { commit: oid(hex), paths: vec![PathBuf::from("a.txt")] }),
    }
}

type Row<'a> = (&'a str, Option<&'a str>, Option<&'a str>, Vec<(String, Oid)>);

#[test]
fn landing_resolutions_names_each_resolved_member_in_landing_order() {
    let r1 = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let r2 = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    let rows: [Row; 3] = [
        ("no resolved member", None, None, vec![]),
        ("earlier resolved, newest plain", Some(r1), None, vec![(GITIO.to_string(), oid(r1))]),
        (
            "both resolved",
            Some(r1),
            Some(r2),
            vec![(GITIO.to_string(), oid(r1)), (LAND.to_string(), oid(r2))],
        ),
    ];
    for (name, earlier, newest, expected) in rows {
        let state = LandingState {
            origin_at_start: oid("1111111111111111111111111111111111111111"),
            earlier: vec![member(GITIO, "gitio", earlier)],
            newest: member(LAND, "land", newest),
            pending: None,
        };
        assert_eq!(landing_resolutions(&state), expected, "{name}");
    }
}
