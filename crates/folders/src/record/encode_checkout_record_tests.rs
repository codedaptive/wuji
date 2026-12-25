// codechi:test zut

use wuji_types::{CheckoutRecord, Oid};

use super::{encode_checkout_record, CheckoutRead};

#[test]
fn encode_checkout_record_rows() {
    let plain = CheckoutRecord {
        branch: "refs/heads/fix-1".to_string(),
        parent: "refs/heads/main".to_string(),
        base: Oid::parse("0123456789abcdef0123456789abcdef01234567").unwrap(),
        paths: vec!["crates/folders".to_string(), "docs".to_string()],
        actor: "agent-b".to_string(),
    };
    let escaped = CheckoutRecord {
        branch: "refs/heads/a\"b".to_string(),
        paths: vec![],
        actor: "line\nbreak\\".to_string(),
        ..plain.clone()
    };
    for (name, record, volume, expected) in [
        (
            "no volume",
            plain.clone(),
            None,
            r#"{"kind":"checkout","branch":"refs/heads/fix-1","parent":"refs/heads/main","base":"0123456789abcdef0123456789abcdef01234567","paths":["crates/folders","docs"],"actor":"agent-b"}"#,
        ),
        (
            "volume",
            plain,
            Some(16777232),
            r#"{"kind":"checkout","branch":"refs/heads/fix-1","parent":"refs/heads/main","base":"0123456789abcdef0123456789abcdef01234567","paths":["crates/folders","docs"],"actor":"agent-b","volume":"16777232"}"#,
        ),
        (
            "escapes and no paths",
            escaped,
            None,
            r#"{"kind":"checkout","branch":"refs/heads/a\"b","parent":"refs/heads/main","base":"0123456789abcdef0123456789abcdef01234567","paths":[],"actor":"line\nbreak\\"}"#,
        ),
    ] {
        assert_eq!(encode_checkout_record(&CheckoutRead { record, volume }), expected, "{name}");
    }
}
