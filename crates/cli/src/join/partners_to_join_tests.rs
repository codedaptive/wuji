// codechi:test rit
//! partners_to_join: the `--with` names when given, else the record's partners with their requests.
//! Unit tests: pure on data.

use ::join::PartnerName;
use folders::{RecordedBase, RequestPartner};
use wuji_types::Oid;

use super::partners_to_join;

fn name(zone: &str, request: Option<&str>) -> PartnerName {
    PartnerName { zone: zone.to_string(), request: request.map(str::to_string) }
}

fn recorded(partners: &[(&str, Option<&str>)]) -> RecordedBase {
    RecordedBase {
        base: Oid::parse(&"1".repeat(40)).unwrap(),
        partners: partners
            .iter()
            .map(|(zone, request)| RequestPartner {
                zone: zone.to_string(),
                tip: Oid::parse(&"2".repeat(40)).unwrap(),
                request: request.map(str::to_string),
            })
            .collect(),
    }
}

#[test]
fn partners_to_join_cases() {
    let rows: Vec<(Vec<PartnerName>, RecordedBase, Vec<PartnerName>)> = vec![
        (vec![], recorded(&[]), vec![]),
        (vec![], recorded(&[("web", None), ("api", Some("r2"))]), vec![name("web", None), name("api", Some("r2"))]),
        (vec![name("web", Some("r3"))], recorded(&[]), vec![name("web", Some("r3"))]),
        (vec![name("api", None)], recorded(&[("web", None)]), vec![name("api", None)]),
    ];
    for (with, record, expected) in rows {
        assert_eq!(partners_to_join(&with, &record), expected, "{with:?} {record:?}");
    }
}
