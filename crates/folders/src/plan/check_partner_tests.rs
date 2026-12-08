use gitio::Oid;
use super::check_partner::check_partner;
use crate::record::RequestPartner;

#[test]
fn check_partner_cases() {
    let tip = Oid::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap();
    for (zone, request, expected) in [
        ("web", None, None),
        ("web", Some("fix-1"), None),
        (".z", None, Some("zone name \".z\" starts with '.' or '-'")),
        (".z", Some("fix-1"), Some("zone name \".z\" starts with '.' or '-'")),
        ("web", Some("a..b"), Some("request name \"a..b\" holds \"..\"")),
        ("web", Some(""), Some("request name \"\" is empty")),
        ("web", Some("a/b"), Some("request name \"a/b\" holds a character other than ASCII letters, digits, '-', '_' or '.'")),
    ] {
        let partner = RequestPartner { zone: zone.into(), request: request.map(Into::into), tip: tip.clone() };
        assert_eq!(check_partner(&partner).map_err(|e| e.reason), expected.map_or(Ok(()), |r| Err(r.to_string())), "{zone} {request:?}");
    }
}
