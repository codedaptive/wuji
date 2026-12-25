// codechi:test rit
//! left_partners: the recorded partners' zones only when the resolve's base has no partners.

use ::join::{Partner, RequestBase};
use folders::{RecordedBase, RequestPartner};
use wuji_types::Oid;

use super::left_partners;

fn oid(c: char) -> Oid {
    Oid::parse(&c.to_string().repeat(40)).expect("a valid oid")
}

fn recorded(zones: &[&str]) -> RecordedBase {
    let partners =
        zones.iter().map(|zone| RequestPartner { zone: zone.to_string(), request: None, tip: oid('b') }).collect();
    RecordedBase { base: oid('a'), partners }
}

#[test]
fn left_partners_cases() {
    let partnerless = RequestBase { base: oid('c'), partners: vec![] };
    let web = Partner { zone: "web".to_string(), request: None, tip: oid('d') };
    let with_partner = RequestBase { base: oid('c'), partners: vec![web] };
    let cases: Vec<(&str, Option<&RequestBase>, RecordedBase, Vec<&str>)> = vec![
        ("no base", None, recorded(&["a", "b"]), vec![]),
        ("base with partners", Some(&with_partner), recorded(&["a", "b"]), vec![]),
        ("partnerless base, partners recorded", Some(&partnerless), recorded(&["a", "b"]), vec!["a", "b"]),
        ("partnerless base, none recorded", Some(&partnerless), recorded(&[]), vec![]),
    ];
    for (name, base, recorded, expected) in cases {
        assert_eq!(left_partners(base, &recorded), expected, "{name}");
    }
}
