use gitio::Oid;
use super::{encode_folder_record, FolderKind, FolderRecord, RequestPartner};
use super::encode_record_and_partners::encode_record_and_partners;

#[test]
fn encode_record_and_partners_cases() {
    let record = FolderRecord {
        kind: FolderKind::Request, zone: "z".into(), request: Some("r".into()),
        base: Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap(),
        work_order_paths: vec!["src".into()], needed_paths: vec![], parent: Some("zone/z".into()),
    };
    let zone = FolderRecord { kind: FolderKind::Zone, request: None, parent: None, ..record.clone() };
    let p = RequestPartner { zone: "p".into(), tip: Oid::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap() };
    let q = RequestPartner { zone: "q".into(), tip: Oid::parse("cccccccccccccccccccccccccccccccccccccccc").unwrap() };
    for (name, record, volume, partners, expected) in [
        ("none", &record, None, vec![], r#"{"kind":"request","zone":"z","request":"r","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":"zone/z"}"#),
        ("one", &record, None, vec![p.clone()], r#"{"kind":"request","zone":"z","request":"r","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":"zone/z","partners":["p:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"]}"#),
        ("two", &record, None, vec![p.clone(), q.clone()], r#"{"kind":"request","zone":"z","request":"r","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":"zone/z","partners":["p:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","q:cccccccccccccccccccccccccccccccccccccccc"]}"#),
        ("volume", &record, Some(16777232), vec![], r#"{"kind":"request","zone":"z","request":"r","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":"zone/z","volume":"16777232"}"#),
        ("volume zero", &record, Some(0), vec![], r#"{"kind":"request","zone":"z","request":"r","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":"zone/z","volume":"0"}"#),
        ("volume max", &record, Some(u64::MAX), vec![], r#"{"kind":"request","zone":"z","request":"r","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":"zone/z","volume":"18446744073709551615"}"#),
        ("volume and partners", &record, Some(7), vec![p.clone(), q.clone()], r#"{"kind":"request","zone":"z","request":"r","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":"zone/z","volume":"7","partners":["p:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","q:cccccccccccccccccccccccccccccccccccccccc"]}"#),
        ("zone volume", &zone, Some(42), vec![], r#"{"kind":"zone","zone":"z","request":null,"base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":null,"volume":"42"}"#),
    ] {
        assert_eq!(encode_record_and_partners(record, volume, &partners), expected, "{name}");
    }
    for record in [&record, &zone] {
        assert_eq!(encode_record_and_partners(record, None, &[]), encode_folder_record(record));
    }
}
