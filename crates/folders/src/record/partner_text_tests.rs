// codechi:test rit
use wuji_types::Oid;
use super::partner_item::partner_item;
use super::partner_text::partner_text;
use super::RequestPartner;

#[test]
fn partner_text_cases() {
    let b = Oid::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap();
    let c = Oid::parse("cccccccccccccccccccccccccccccccccccccccc").unwrap();
    for (zone, request, tip, expected) in [
        ("p", None, &b, "p:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"),
        ("web", None, &c, "web:cccccccccccccccccccccccccccccccccccccccc"),
        ("p", Some("r1"), &b, "p/r1:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"),
        ("api", Some("fix-2"), &c, "api/fix-2:cccccccccccccccccccccccccccccccccccccccc"),
    ] {
        let partner = RequestPartner { zone: zone.into(), request: request.map(Into::into), tip: tip.clone() };
        assert_eq!(partner_text(&partner), expected);
        assert_eq!(partner_item(expected), Ok(partner), "{expected}");
    }
}
