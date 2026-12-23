// codechi:test rit
use wuji_types::Oid;
use super::partner_item::partner_item;
use super::RequestPartner;

const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

#[test]
fn partner_item_cases() {
    let tip = Oid::parse(B).unwrap();
    for (item, zone, request) in [("p:", "p", None), ("web:", "web", None), ("p/r1:", "p", Some("r1")), ("api/fix-2:", "api", Some("fix-2"))] {
        let item = format!("{item}{B}");
        let expected = RequestPartner { zone: zone.into(), request: request.map(Into::into), tip: tip.clone() };
        assert_eq!(partner_item(&item), Ok(expected), "{item}");
    }
    for item in [
        format!("p{B}"), format!("a b:{B}"), format!(".x:{B}"), format!("p/a..b:{B}"), format!("p/:{B}"),
        format!("/r:{B}"), format!("p/r/s:{B}"), "p:nope".to_string(), "p/r:nope".to_string(),
    ] {
        let reason = partner_item(&item).unwrap_err();
        assert!(reason.contains(&format!("partner {item:?}")), "{item}: {reason}");
    }
}
