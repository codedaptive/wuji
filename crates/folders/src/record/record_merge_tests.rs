// codechi:test rit
use wuji_types::{FolderKind, Oid, RecordedBase, RequestPartner};
use super::record_merge::record_merge;
use super::{parse_record_json, RecordJsonValue};

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const C: &str = "cccccccccccccccccccccccccccccccccccccccc";

/// The value of the one member of `{"merge":<value>}`.
fn slot(value: &str) -> Option<RecordJsonValue> {
    parse_record_json(&format!("{{\"merge\":{value}}}")).unwrap().pop().map(|(_, v)| v)
}

#[test]
fn record_merge_cases() {
    let good = format!(r#"{{"base":"{A}","partners":["p:{B}","q:{C}"]}}"#);
    let partner = |zone: &str, tip: &str| RequestPartner { zone: zone.into(), request: None, tip: Oid::parse(tip).unwrap() };
    let expected = RecordedBase { base: Oid::parse(A).unwrap(), partners: vec![partner("p", B), partner("q", C)] };
    assert_eq!(record_merge(slot(&good), FolderKind::Zone), Ok(Some(expected)));
    let reordered = format!(r#"{{"partners":["p:{B}"],"base":"{A}"}}"#);
    let expected = RecordedBase { base: Oid::parse(A).unwrap(), partners: vec![partner("p", B)] };
    assert_eq!(record_merge(slot(&reordered), FolderKind::Zone), Ok(Some(expected)));
    assert_eq!(record_merge(None, FolderKind::Zone), Ok(None));
    assert_eq!(record_merge(None, FolderKind::Request), Ok(None));
    for (kind, value, token) in [
        (FolderKind::Request, good.clone(), "\"merge\" key on a request record".to_string()),
        (FolderKind::Attempt(1), good.clone(), "\"merge\" key on an attempt record".to_string()),
        (FolderKind::Zone, format!("\"{A}\""), "merge is not an object".to_string()),
        (FolderKind::Zone, format!(r#"{{"partners":["p:{B}"]}}"#), "missing key \"base\" in merge".to_string()),
        (FolderKind::Zone, format!(r#"{{"base":"{A}"}}"#), "missing key \"partners\" in merge".to_string()),
        (FolderKind::Zone, format!(r#"{{"base":"{A}","partners":["p:{B}"],"x":null}}"#), "unknown key \"x\" in merge".to_string()),
        (FolderKind::Zone, format!(r#"{{"base":"{A}","base":"{A}","partners":["p:{B}"]}}"#), "key \"base\" appears twice in merge".to_string()),
        (FolderKind::Zone, format!(r#"{{"base":"{A}","partners":["p:{B}"],"partners":["p:{B}"]}}"#), "key \"partners\" appears twice in merge".to_string()),
        (FolderKind::Zone, format!(r#"{{"base":"nope","partners":["p:{B}"]}}"#), "merge base \"nope\" is not a git object id".to_string()),
        (FolderKind::Zone, format!(r#"{{"base":null,"partners":["p:{B}"]}}"#), "merge base is not a string".to_string()),
        (FolderKind::Zone, format!(r#"{{"base":"{A}","partners":[]}}"#), "merge partners is empty".to_string()),
        (FolderKind::Zone, format!(r#"{{"base":"{A}","partners":"p:{B}"}}"#), "merge partners is not an array of strings".to_string()),
        (FolderKind::Zone, format!(r#"{{"base":"{A}","partners":["p/r:{B}"]}}"#), format!("merge partner \"p/r:{B}\" names a request")),
        (FolderKind::Zone, format!(r#"{{"base":"{A}","partners":["p{B}"]}}"#), format!("partner \"p{B}\"")),
        (FolderKind::Zone, format!(r#"{{"base":"{A}","partners":["p:nope"]}}"#), "partner \"p:nope\"".to_string()),
    ] {
        let reason = record_merge(slot(&value), kind).unwrap_err();
        assert!(reason.contains(&token), "{value}: {reason}");
    }
}
