use gitio::Oid;
use super::{FolderKind, FolderRecord, RequestPartner};
use super::decode_record_and_partners::decode_record_and_partners;
use super::encode_record_and_partners::encode_record_and_partners;

#[test]
fn decode_record_and_partners_cases() {
    let record = FolderRecord {
        kind: FolderKind::Request, zone: "z".into(), request: Some("r".into()),
        base: Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap(),
        work_order_paths: vec!["src".into()], needed_paths: vec![], parent: Some("zone/z".into()),
    };
    let zone_record = FolderRecord { kind: FolderKind::Zone, request: None, parent: None, ..record.clone() };
    let attempt_record = FolderRecord { kind: FolderKind::Attempt(2), parent: Some("req/z/r".into()), ..record.clone() };
    let p = RequestPartner { zone: "p".into(), tip: Oid::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap() };
    let q = RequestPartner { zone: "q".into(), tip: Oid::parse("cccccccccccccccccccccccccccccccccccccccc").unwrap() };
    let plain = r#"{"kind":"request","zone":"z","request":"r","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":"zone/z"}"#;
    let one = r#"{"kind":"request","zone":"z","request":"r","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":"zone/z","partners":["p:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"]}"#;
    let two = r#"{"kind":"request","zone":"z","request":"r","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":"zone/z","partners":["p:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","q:cccccccccccccccccccccccccccccccccccccccc"]}"#;
    let volume = r#"{"kind":"request","zone":"z","request":"r","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":"zone/z","volume":"16777232"}"#;
    let volume_two = r#"{"kind":"request","zone":"z","request":"r","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":"zone/z","volume":"7","partners":["p:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","q:cccccccccccccccccccccccccccccccccccccccc"]}"#;
    let volume_first = r#"{"volume":"0","kind":"request","zone":"z","request":"r","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":"zone/z"}"#;
    let zone_volume = r#"{"kind":"zone","zone":"z","request":null,"base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":null,"volume":"42"}"#;
    let attempt_volume = r#"{"kind":"attempt","attempt":"2","zone":"z","request":"r","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":"req/z/r","volume":"18446744073709551615"}"#;
    for (name, text, expected) in [
        ("none", plain, (record.clone(), None, vec![])),
        ("one", one, (record.clone(), None, vec![p.clone()])),
        ("two", two, (record.clone(), None, vec![p.clone(), q.clone()])),
        ("volume", volume, (record.clone(), Some(16777232), vec![])),
        ("volume and partners", volume_two, (record.clone(), Some(7), vec![p.clone(), q.clone()])),
        ("volume key first", volume_first, (record.clone(), Some(0), vec![])),
        ("zone volume", zone_volume, (zone_record.clone(), Some(42), vec![])),
        ("attempt volume", attempt_volume, (attempt_record.clone(), Some(u64::MAX), vec![])),
    ] {
        assert_eq!(decode_record_and_partners(text), Ok(expected), "{name}");
    }
    let zone = one.replace("\"kind\":\"request\"", "\"kind\":\"zone\"").replace("\"request\":\"r\"", "\"request\":null");
    let attempt = one.replace("\"kind\":\"request\"", "\"kind\":\"attempt\",\"attempt\":\"1\"");
    let empty = one.replace("[\"p:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\"]", "[]");
    let non_array = one.replace("[\"p:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\"]", "null");
    let duplicate = one.replace("\"partners\":[", "\"partners\":[],\"partners\":[");
    let missing_colon = one.replace("p:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", "pbbbb");
    let bad_zone = one.replace("p:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", "a b:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb");
    let dot_zone = one.replace("p:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", ".x:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb");
    let bad_oid = one.replace("p:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", "p:nope");
    let leading_zero = volume.replace("\"16777232\"", "\"016777232\"");
    let non_digit = volume.replace("\"16777232\"", "\"1677723x\"");
    let over_u64 = volume.replace("\"16777232\"", "\"18446744073709551616\"");
    let volume_null = volume.replace("\"16777232\"", "null");
    let volume_array = volume.replace("\"16777232\"", "[\"1\"]");
    let volume_twice = volume.replace("\"volume\":", "\"volume\":\"1\",\"volume\":");
    for (text, token) in [
        (zone, "\"partners\" key on a zone record"), (attempt, "\"partners\" key on an attempt record"),
        (empty, "partners is empty"), (non_array, "partners is not an array of strings"), (duplicate, "appears twice"),
        (missing_colon, "partner \"pbbbb\""), (bad_zone, "partner \"a b:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\""),
        (dot_zone, "partner \".x:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\""), (bad_oid, "partner \"p:nope\""),
        (leading_zero, "volume \"016777232\""), (non_digit, "volume \"1677723x\""),
        (over_u64, "volume \"18446744073709551616\""), (volume_null, "volume is not a string"),
        (volume_array, "volume is not a string"), (volume_twice, "key \"volume\" appears twice"),
    ] {
        let error = decode_record_and_partners(&text).unwrap_err();
        assert!(error.reason.contains(token), "{text}: {:?}", error.reason);
    }
    for (record, volume, partners) in [
        (&record, None, vec![]), (&record, None, vec![p.clone()]), (&record, None, vec![q.clone(), p.clone()]),
        (&record, Some(0), vec![]), (&record, Some(16777232), vec![p.clone(), q.clone()]),
        (&zone_record, None, vec![]), (&zone_record, Some(u64::MAX), vec![]), (&attempt_record, Some(3), vec![]),
    ] {
        let text = encode_record_and_partners(record, volume, &partners);
        assert_eq!(decode_record_and_partners(&text), Ok((record.clone(), volume, partners)), "{text}");
    }
}
