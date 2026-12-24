// codechi:test zut
use super::{landing_requests, LandingMember, LandingState};
use wuji_types::Oid;
use wuji_types::ChangeId;

fn member(id: &str, zone: &str, request: Option<&str>) -> LandingMember {
    LandingMember {
        change_id: ChangeId::parse(id).unwrap(),
        zone: zone.to_string(),
        request: request.map(str::to_string),
        squash: Oid::parse("2222222222222222222222222222222222222222").unwrap(),
        integration: Oid::parse("3333333333333333333333333333333333333333").unwrap(),
        resolution: None,
    }
}

fn row(id: &str, zone: &str, request: &str) -> (String, String, String) {
    (id.to_string(), zone.to_string(), request.to_string())
}

#[test]
fn landing_requests_names_each_request_member_in_landing_order() {
    const A: &str = "zyxwvutsrqponmlkzyxwvutsrqponmlk";
    const B: &str = "klmnopqrstuvwxyzklmnopqrstuvwxyz";
    const C: &str = "mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm";
    let rows = [
        ("one zone squash", vec![], member(B, "land", None), vec![]),
        ("one request squash", vec![], member(B, "land", Some("docs-fix")), vec![row(B, "land", "docs-fix")]),
        ("no request in a batch", vec![member(A, "gitio", None)], member(B, "land", None), vec![]),
        (
            "the earlier member a request",
            vec![member(A, "gitio", Some("r1")), member(C, "join", None)],
            member(B, "land", None),
            vec![row(A, "gitio", "r1")],
        ),
        (
            "two requests, in landing order",
            vec![member(A, "gitio", Some("r1")), member(C, "join", None)],
            member(B, "land", Some("docs-fix")),
            vec![row(A, "gitio", "r1"), row(B, "land", "docs-fix")],
        ),
    ];
    for (name, earlier, newest, expected) in rows {
        let state = LandingState {
            origin_at_start: Oid::parse("1111111111111111111111111111111111111111").unwrap(),
            earlier,
            newest,
            pending: None,
        };
        assert_eq!(landing_requests(&state), expected, "{name}");
    }
}
