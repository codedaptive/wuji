// codechi:test rit
//! recorded_base_of: the base and each partner carried over field for field, partners in order.

use ::join::{Partner, RequestBase};
use folders::{RecordedBase, RequestPartner};
use wuji_types::Oid;

use super::recorded_base_of;

fn oid(c: char) -> Oid {
    Oid::parse(&c.to_string().repeat(40)).expect("a valid oid")
}

#[test]
fn recorded_base_of_cases() {
    let cases: Vec<(&str, RequestBase, RecordedBase)> = vec![
        (
            "no partners",
            RequestBase { base: oid('a'), partners: vec![] },
            RecordedBase { base: oid('a'), partners: vec![] },
        ),
        (
            "two partners in order",
            RequestBase {
                base: oid('a'),
                partners: vec![
                    Partner { zone: "web".to_string(), tip: oid('b'), request: None },
                    Partner { zone: "api".to_string(), tip: oid('c'), request: None },
                ],
            },
            RecordedBase {
                base: oid('a'),
                partners: vec![
                    RequestPartner { zone: "web".to_string(), tip: oid('b'), request: None },
                    RequestPartner { zone: "api".to_string(), tip: oid('c'), request: None },
                ],
            },
        ),
        (
            "a request partner's request is carried",
            RequestBase {
                base: oid('a'),
                partners: vec![Partner { zone: "web".to_string(), tip: oid('b'), request: Some("WO-x".to_string()) }],
            },
            RecordedBase {
                base: oid('a'),
                partners: vec![RequestPartner {
                    zone: "web".to_string(),
                    tip: oid('b'),
                    request: Some("WO-x".to_string()),
                }],
            },
        ),
    ];
    for (name, base, expected) in cases {
        assert_eq!(recorded_base_of(&base), expected, "case {name}");
    }
}
