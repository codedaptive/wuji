// codechi:test zut
use crate::kept_partner_merge::kept_partner_merge;
use wuji_types::{LeftPartner, Oid, Partner, RequestBase, ResolvedBase};

#[test]
fn kept_partner_merge_rows() {
    let mut failures = Vec::new();
    for (label, has_partners, has_left, expected) in [
        ("partners and none left", true, false, Some("1111111111111111111111111111111111111111")),
        ("no partners and none left", false, false, None),
        ("partners and some left", true, true, None),
        ("no partners and some left", false, true, None),
    ] {
        let row = std::panic::catch_unwind(|| {
            let resolved = ResolvedBase {
                base: RequestBase {
                    base: Oid::parse("1111111111111111111111111111111111111111").unwrap(),
                    partners: if has_partners {
                        vec![Partner { zone: "partner".into(), request: None, tip: Oid::parse("2222222222222222222222222222222222222222").unwrap() }]
                    } else { vec![] },
                },
                left_partners: if has_left {
                    vec![LeftPartner { zone: "partner".into(), files: vec!["file".into()] }]
                } else { vec![] },
            };
            assert_eq!(kept_partner_merge(&resolved), expected.map(|hex| Oid::parse(hex).unwrap()).as_ref(), "{label}");
        });
        if row.is_err() { failures.push(label); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
