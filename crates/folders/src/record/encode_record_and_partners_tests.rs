// codechi:test rit
use wuji_types::{FolderKind, FolderRecord, Oid, RecordedBase, RequestPartner};
use super::{encode_folder_record, RecordRead};
use super::encode_record_and_partners::encode_record_and_partners;

#[test]
fn encode_record_and_partners_cases() {
    let record = FolderRecord {
        kind: FolderKind::Request, zone: "z".into(), request: Some("r".into()),
        base: Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap(),
        work_order_paths: vec!["src".into()], needed_paths: vec![], parent: Some("zone/z".into()),
    };
    let zone = FolderRecord { kind: FolderKind::Zone, request: None, parent: None, ..record.clone() };
    let p = RequestPartner { zone: "p".into(), request: None, tip: Oid::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap() };
    let q = RequestPartner { zone: "q".into(), request: None, tip: Oid::parse("cccccccccccccccccccccccccccccccccccccccc").unwrap() };
    let pr = RequestPartner { request: Some("r2".into()), ..p.clone() };
    let merge = RecordedBase { base: Oid::parse("dddddddddddddddddddddddddddddddddddddddd").unwrap(), partners: vec![p.clone(), q.clone()] };
    let read = |record: &FolderRecord, volume, partners: Vec<RequestPartner>, merge| RecordRead { record: record.clone(), volume, partners, merge };
    for (name, read, expected) in [
        ("none", read(&record, None, vec![], None), r#"{"kind":"request","zone":"z","request":"r","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":"zone/z"}"#),
        ("one", read(&record, None, vec![p.clone()], None), r#"{"kind":"request","zone":"z","request":"r","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":"zone/z","partners":["p:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"]}"#),
        ("two", read(&record, None, vec![p.clone(), q.clone()], None), r#"{"kind":"request","zone":"z","request":"r","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":"zone/z","partners":["p:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","q:cccccccccccccccccccccccccccccccccccccccc"]}"#),
        ("request partner", read(&record, None, vec![pr.clone(), q.clone()], None), r#"{"kind":"request","zone":"z","request":"r","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":"zone/z","partners":["p/r2:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","q:cccccccccccccccccccccccccccccccccccccccc"]}"#),
        ("volume", read(&record, Some(16777232), vec![], None), r#"{"kind":"request","zone":"z","request":"r","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":"zone/z","volume":"16777232"}"#),
        ("volume zero", read(&record, Some(0), vec![], None), r#"{"kind":"request","zone":"z","request":"r","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":"zone/z","volume":"0"}"#),
        ("volume max", read(&record, Some(u64::MAX), vec![], None), r#"{"kind":"request","zone":"z","request":"r","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":"zone/z","volume":"18446744073709551615"}"#),
        ("volume and partners", read(&record, Some(7), vec![p.clone(), q.clone()], None), r#"{"kind":"request","zone":"z","request":"r","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":"zone/z","volume":"7","partners":["p:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","q:cccccccccccccccccccccccccccccccccccccccc"]}"#),
        ("zone volume", read(&zone, Some(42), vec![], None), r#"{"kind":"zone","zone":"z","request":null,"base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":null,"volume":"42"}"#),
        ("zone merge", read(&zone, None, vec![], Some(merge.clone())), r#"{"kind":"zone","zone":"z","request":null,"base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":null,"merge":{"base":"dddddddddddddddddddddddddddddddddddddddd","partners":["p:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","q:cccccccccccccccccccccccccccccccccccccccc"]}}"#),
        ("zone volume and merge", read(&zone, Some(42), vec![], Some(merge.clone())), r#"{"kind":"zone","zone":"z","request":null,"base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":null,"volume":"42","merge":{"base":"dddddddddddddddddddddddddddddddddddddddd","partners":["p:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","q:cccccccccccccccccccccccccccccccccccccccc"]}}"#),
    ] {
        assert_eq!(encode_record_and_partners(&read), expected, "{name}");
    }
    for record in [&record, &zone] {
        assert_eq!(encode_record_and_partners(&read(record, None, vec![], None)), encode_folder_record(record));
    }
}
