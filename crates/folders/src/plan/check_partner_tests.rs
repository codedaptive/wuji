// codechi:test rit
//! The zone is checked, the request only when present, and the owner's refusal passes through unchanged.

use wuji_types::Oid;
use super::check_partner::check_partner;
use super::{request_branch, zone_branch};
use crate::record::RequestPartner;

#[test]
fn check_partner_cases() {
    let tip = Oid::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap();
    for (zone, request, expected) in [
        ("web", None, None),
        ("web", Some("fix-1"), None),
        (".z", None, Some(zone_branch(".z").unwrap_err().reason)),
        (".z", Some("fix-1"), Some(zone_branch(".z").unwrap_err().reason)),
        ("web", Some("a..b"), Some(request_branch("web", "a..b").unwrap_err().reason)),
    ] {
        let partner = RequestPartner { zone: zone.into(), request: request.map(Into::into), tip: tip.clone() };
        assert_eq!(check_partner(&partner).map_err(|e| e.reason), expected.map_or(Ok(()), Err), "{zone} {request:?}");
    }
}
