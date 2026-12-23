// codechi:test zut
use super::zone_sub_verb;

#[test]
fn zone_sub_verb_cases() {
    let rows: &[(&[&str], Result<(), &str>)] = &[
        (&["set"], Ok(())),
        (&["set", "extra"], Ok(())),
        (&[], Err("zone needs a sub-verb: set")),
        (&["get"], Err("unknown zone sub-verb \"get\"")),
        (&["SET"], Err("unknown zone sub-verb \"SET\"")),
    ];
    for (words, expected) in rows {
        let actual = zone_sub_verb(&words.iter().map(ToString::to_string).collect::<Vec<_>>());
        assert_eq!(actual, expected.map_err(str::to_string), "{words:?}");
    }
}
