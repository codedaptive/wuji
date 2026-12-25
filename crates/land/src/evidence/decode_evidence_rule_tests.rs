// codechi:test zut
use super::decode_evidence_rule;
use wuji_types::{EvidenceRule, HotfixRule};

#[test]
fn decode_evidence_rule_cases() {
    for (text, expected) in [
        (r#"{"other":{"evidence":false}}"#, (None, None)),
        (
            r#"{"evidence":{"land":["review"],"publish":["ci"]}}"#,
            (Some(EvidenceRule { land: vec!["review".into()], publish: vec!["ci".into()] }), None),
        ),
        (
            r#"{"evidence":{"land":[],"publish":[],"hotfix":[]}}"#,
            (Some(EvidenceRule { land: vec![], publish: vec![] }), Some(HotfixRule { names: vec![] })),
        ),
        (
            r#"{"a":true,"evidence":{"hotfix":["z|y",""],"publish":[],"land":["b","a"]}}"#,
            (
                Some(EvidenceRule { land: vec!["b".into(), "a".into()], publish: vec![] }),
                Some(HotfixRule { names: vec!["z|y".into(), "".into()] }),
            ),
        ),
    ] {
        assert_eq!(decode_evidence_rule(text), Ok(expected), "{text}");
    }
    for (text, key) in [
        ("[1]", "object"),
        ("{", "the text ends before the config is complete"),
        ("{}!", "after the value"),
        (r#"{"evidence":null}"#, "evidence"),
        (r#"{"evidence":{"land":[]}}"#, "publish"),
        (r#"{"evidence":{"publish":[]}}"#, "land"),
        (r#"{"evidence":{"land":[],"publish":[],"extra":[]}}"#, "extra"),
        (r#"{"evidence":{"land":[],"publish":[],"land":[]}}"#, "land"),
        (r#"{"evidence":{"land":[],"publish":[]},"evidence":{"land":[],"publish":[]}}"#, "evidence"),
        (r#"{"evidence":{"land":true,"publish":[]}}"#, "evidence.land"),
        (r#"{"evidence":{"land":[],"publish":["ci",2]}}"#, "evidence.publish"),
        (r#"{"evidence":{"land":[],"publish":[],"hotfix":[null]}}"#, "evidence.hotfix"),
    ] {
        let reason = decode_evidence_rule(text).unwrap_err();
        assert!(reason.contains(key), "{text}: {reason}");
    }
}
