// codechi:test rit
use wuji_types::Oid;
use super::{FolderKind, FolderRecord, RecordRead, RecordedBase, RequestPartner};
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
    let p = RequestPartner { zone: "p".into(), request: None, tip: Oid::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap() };
    let q = RequestPartner { zone: "q".into(), request: None, tip: Oid::parse("cccccccccccccccccccccccccccccccccccccccc").unwrap() };
    let pr = RequestPartner { request: Some("r2".into()), ..p.clone() };
    let merge = RecordedBase { base: Oid::parse("dddddddddddddddddddddddddddddddddddddddd").unwrap(), partners: vec![p.clone(), q.clone()] };
    let read = |record: &FolderRecord, volume, partners: Vec<RequestPartner>, merge| RecordRead { record: record.clone(), volume, partners, merge };
    let plain = r#"{"kind":"request","zone":"z","request":"r","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":"zone/z"}"#;
    let one = r#"{"kind":"request","zone":"z","request":"r","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":"zone/z","partners":["p:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"]}"#;
    let two = r#"{"kind":"request","zone":"z","request":"r","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":"zone/z","partners":["p:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","q:cccccccccccccccccccccccccccccccccccccccc"]}"#;
    let volume = r#"{"kind":"request","zone":"z","request":"r","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":"zone/z","volume":"16777232"}"#;
    let volume_two = r#"{"kind":"request","zone":"z","request":"r","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":"zone/z","volume":"7","partners":["p:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","q:cccccccccccccccccccccccccccccccccccccccc"]}"#;
    let volume_first = r#"{"volume":"0","kind":"request","zone":"z","request":"r","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":"zone/z"}"#;
    let zone_volume = r#"{"kind":"zone","zone":"z","request":null,"base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":null,"volume":"42"}"#;
    let attempt_volume = r#"{"kind":"attempt","attempt":"2","zone":"z","request":"r","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":"req/z/r","volume":"18446744073709551615"}"#;
    let request_item = r#"{"kind":"request","zone":"z","request":"r","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":"zone/z","partners":["p/r2:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","q:cccccccccccccccccccccccccccccccccccccccc"]}"#;
    let zone_merge = r#"{"kind":"zone","zone":"z","request":null,"base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["src"],"needed_paths":[],"parent":null,"volume":"42","merge":{"base":"dddddddddddddddddddddddddddddddddddddddd","partners":["p:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","q:cccccccccccccccccccccccccccccccccccccccc"]}}"#;
    for (name, text, expected) in [
        ("none", plain, read(&record, None, vec![], None)),
        ("one", one, read(&record, None, vec![p.clone()], None)),
        ("two", two, read(&record, None, vec![p.clone(), q.clone()], None)),
        ("volume", volume, read(&record, Some(16777232), vec![], None)),
        ("volume and partners", volume_two, read(&record, Some(7), vec![p.clone(), q.clone()], None)),
        ("volume key first", volume_first, read(&record, Some(0), vec![], None)),
        ("zone volume", zone_volume, read(&zone_record, Some(42), vec![], None)),
        ("attempt volume", attempt_volume, read(&attempt_record, Some(u64::MAX), vec![], None)),
        ("request partner item", request_item, read(&record, None, vec![pr.clone(), q.clone()], None)),
        ("zone merge", zone_merge, read(&zone_record, Some(42), vec![], Some(merge.clone()))),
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
    let merge_text = &zone_merge[zone_merge.find(",\"merge\"").unwrap()..zone_merge.len() - 1];
    let merge_request = volume.replace("}", &format!("{merge_text}}}"));
    let merge_attempt = attempt_volume.replace("}", &format!("{merge_text}}}"));
    let merge_malformed = zone_merge.replace("\"merge\":{\"base\"", "\"merge\":{\"bass\"");
    let merge_request_item = zone_merge.replace("\"p:bbbb", "\"p/r2:bbbb");
    let bad_request_item = request_item.replace("p/r2:", "p/:");
    for (text, token) in [
        (zone, "\"partners\" key on a zone record"), (attempt, "\"partners\" key on an attempt record"),
        (empty, "partners is empty"), (non_array, "partners is not an array of strings"), (duplicate, "appears twice"),
        (missing_colon, "partner \"pbbbb\""), (bad_zone, "partner \"a b:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\""),
        (dot_zone, "partner \".x:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\""), (bad_oid, "partner \"p:nope\""),
        (leading_zero, "volume \"016777232\""), (non_digit, "volume \"1677723x\""),
        (over_u64, "volume \"18446744073709551616\""), (volume_null, "volume is not a string"),
        (volume_array, "volume is not a string"), (volume_twice, "key \"volume\" appears twice"),
        (merge_request, "\"merge\" key on a request record"), (merge_attempt, "\"merge\" key on an attempt record"),
        (merge_malformed, "unknown key \"bass\" in merge"), (merge_request_item, "names a request"),
        (bad_request_item, "partner \"p/:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\""),
    ] {
        let error = decode_record_and_partners(&text).unwrap_err();
        assert!(error.reason.contains(token), "{text}: {:?}", error.reason);
    }
    for read in [
        read(&record, None, vec![], None), read(&record, None, vec![p.clone()], None),
        read(&record, None, vec![q.clone(), p.clone()], None), read(&record, Some(0), vec![], None),
        read(&record, Some(16777232), vec![p.clone(), q.clone()], None), read(&record, None, vec![pr.clone()], None),
        read(&record, Some(5), vec![q.clone(), pr.clone()], None), read(&zone_record, None, vec![], None),
        read(&zone_record, Some(u64::MAX), vec![], None), read(&zone_record, None, vec![], Some(merge.clone())),
        read(&zone_record, Some(9), vec![], Some(merge.clone())), read(&attempt_record, Some(3), vec![], None),
    ] {
        let text = encode_record_and_partners(&read);
        assert_eq!(decode_record_and_partners(&text), Ok(read), "{text}");
    }
}
