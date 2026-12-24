// codechi:test zut

use super::integration_follows;
use wuji_types::Oid;

const O: &str = "1111111111111111111111111111111111111111";
const I: &str = "2222222222222222222222222222222222222222";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

#[test]
fn integration_follows_rows() {
    let rows = [
        ("no landing, integration at origin", false, O, true),
        ("no landing, integration elsewhere", false, I, false),
        ("landing in flight, integration at origin", true, O, false),
        ("landing in flight, integration elsewhere", true, I, false),
    ];
    for (case, landing, integration, expected) in rows {
        assert_eq!(integration_follows(landing, &oid(integration), &oid(O)), expected, "{case}");
    }
}
