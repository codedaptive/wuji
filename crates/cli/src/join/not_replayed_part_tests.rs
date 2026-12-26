// codechi:test zut
use wuji_types::Oid;

use super::not_replayed_part;
use verbs::report::OutValue;

type Row<'a> = (&'a str, &'a [&'a str], &'a [&'a str], Option<OutValue>);

const FIRST: &str = "0123456789abcdef0123456789abcdef01234567";
const SECOND: &str = "fedcba9876543210fedcba9876543210fedcba98";

#[test]
fn not_replayed_part_lists_each_commit_in_order() {
    let rows: [Row; 2] = [
        ("none", &[], &[], None),
        (
            "two commits",
            &[FIRST, SECOND],
            &[
                "0123456789ab not replayed: a bridge merge keeps it as a partner's commit",
                "fedcba987654 not replayed: a bridge merge keeps it as a partner's commit",
            ],
            Some(OutValue::Texts(vec![FIRST.to_string(), SECOND.to_string()])),
        ),
    ];
    for (case, ids, lines, value) in rows {
        let ids: Vec<Oid> = ids.iter().map(|hex| Oid::parse(hex).unwrap()).collect();
        let (got_lines, got_field) = not_replayed_part(&ids);
        assert_eq!(got_lines, lines, "{case}");
        assert_eq!(got_field, value.map(|value| ("not_replayed".to_string(), value)), "{case}");
    }
}
