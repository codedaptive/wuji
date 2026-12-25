use super::{push_fields, PushFacts};
use verbs::report::OutValue;

#[test]
fn push_fields_are_ordered_and_absent_values_are_null() {
    let rows = [
        ("empty", PushFacts::default(), vec![
            ("saved", OutValue::Raw(vec![])),
            ("commit", OutValue::Null),
            ("remote", OutValue::Null),
            ("ref", OutValue::Null),
            ("remote_commit", OutValue::Null),
            ("unsaved", OutValue::Texts(vec![])),
            ("kept", OutValue::Null),
            ("reason", OutValue::Null),
        ]),
        ("named", PushFacts { remote: Some("cloud".into()), refname: Some("refs/heads/req/cli/task".into()), unsaved: vec!["notes.txt".into()], reason: Some("offline".into()), ..PushFacts::default() }, vec![
            ("saved", OutValue::Raw(vec![])),
            ("commit", OutValue::Null),
            ("remote", OutValue::Text("cloud".into())),
            ("ref", OutValue::Text("refs/heads/req/cli/task".into())),
            ("remote_commit", OutValue::Null),
            ("unsaved", OutValue::Texts(vec!["notes.txt".into()])),
            ("kept", OutValue::Null),
            ("reason", OutValue::Text("offline".into())),
        ]),
    ];
    for (name, facts, expected) in rows {
        let expected = expected.into_iter().map(|(key, value)| (key.to_string(), value)).collect::<Vec<_>>();
        assert_eq!(push_fields(&facts), expected, "{name}");
    }
}
