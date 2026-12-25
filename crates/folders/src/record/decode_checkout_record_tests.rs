// codechi:test zut

use wuji_types::{CheckoutRecord, Oid, RecordError};

use super::{decode_checkout_record, encode_checkout_record, CheckoutRead};

const TEXT: &str = r#"{"kind":"checkout","branch":"refs/heads/fix-1","parent":"refs/heads/main","base":"0123456789abcdef0123456789abcdef01234567","paths":["docs"],"actor":"agent-b","volume":"7"}"#;

fn read(branch: &str, paths: &[&str], actor: &str, volume: Option<u64>) -> CheckoutRead {
    CheckoutRead {
        record: CheckoutRecord {
            branch: branch.to_string(),
            parent: "refs/heads/main".to_string(),
            base: Oid::parse("0123456789abcdef0123456789abcdef01234567").unwrap(),
            paths: paths.iter().map(|p| p.to_string()).collect(),
            actor: actor.to_string(),
        },
        volume,
    }
}

#[test]
fn decode_checkout_record_accepts() {
    let reordered = " { \"volume\":\"7\", \"actor\":\"agent-b\",\n\"paths\":[ \"docs\" ],\
                     \"base\":\"0123456789abcdef0123456789abcdef01234567\",\"parent\":\"refs/heads/main\",\
                     \"branch\":\"refs/heads/fix-1\",\"kind\":\"checkout\" }\n";
    for (name, text) in [("written order", TEXT), ("any order and whitespace", reordered)] {
        assert_eq!(decode_checkout_record(text), Ok(read("refs/heads/fix-1", &["docs"], "agent-b", Some(7))), "{name}");
    }
}

#[test]
fn decode_checkout_record_inverts_encode() {
    for given in [
        read("refs/heads/fix-1", &[], "agent-b", None),
        read("refs/heads/fix-1", &["."], "agent-b", Some(0)),
        read("refs/heads/fix-1", &["crates/folders", "docs"], "", Some(u64::MAX)),
        read("refs/heads/q\"uote", &["new\nline", "back\\slash", "\u{1}é主"], "tab\there", None),
    ] {
        assert_eq!(decode_checkout_record(&encode_checkout_record(&given)), Ok(given));
    }
}

#[test]
fn decode_checkout_record_refuses() {
    for (name, from, to, reason) in [
        ("no kind", r#""kind":"checkout","#, "", r#"missing key "kind""#),
        ("no branch", r#""branch":"refs/heads/fix-1","#, "", r#"missing key "branch""#),
        ("no parent", r#""parent":"refs/heads/main","#, "", r#"missing key "parent""#),
        ("no base", r#""base":"0123456789abcdef0123456789abcdef01234567","#, "", r#"missing key "base""#),
        ("no paths", r#""paths":["docs"],"#, "", r#"missing key "paths""#),
        ("no actor", r#""actor":"agent-b","#, "", r#"missing key "actor""#),
        ("unknown key", r#""actor""#, r#""zone":"folders","actor""#, r#"unknown key "zone""#),
        ("twice", r#""actor""#, r#""branch":"refs/heads/b","actor""#, r#"key "branch" appears twice"#),
        ("wrong kind", r#""checkout""#, r#""request""#, r#"kind "request" is not "checkout""#),
        ("bad base", "0123456789abcdef0123456789abcdef01234567", "HEAD", r#"base "HEAD" is not a git object id"#),
        ("paths not an array", r#"["docs"]"#, r#""docs""#, "paths is not an array of strings"),
        ("volume not a string", r#""7""#, "null", "volume is not a string"),
        ("torn", r#","volume":"7"}"#, "", "the text ends before the record is complete"),
    ] {
        assert_eq!(
            decode_checkout_record(&TEXT.replace(from, to)),
            Err(RecordError { reason: reason.to_string() }),
            "{name}"
        );
    }
}
