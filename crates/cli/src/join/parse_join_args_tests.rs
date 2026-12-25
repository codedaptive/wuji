// codechi:test rit
//! parse_join_args: each `--with` form read as a partner, and each refused word named.

use wuji_types::PartnerName;

use super::parse_join_args;

/// Words, and the partners read or a word the refusal must name.
type Row = (&'static [&'static str], Result<Vec<PartnerName>, &'static str>);

fn name(zone: &str, request: Option<&str>) -> PartnerName {
    PartnerName { zone: zone.to_string(), request: request.map(str::to_string) }
}

#[test]
fn parse_join_args_cases() {
    let rows: Vec<Row> = vec![
        (&[], Ok(vec![])),
        (&["--with", "b", "--with=c/r2", "--with", "d/r3"],
            Ok(vec![name("b", None), name("c", Some("r2")), name("d", Some("r3"))])),
        (&["unexpected"], Err("unexpected")),
        (&["--with", "b", "extra"], Err("extra")),
        (&["--with"], Err("--with")),
        (&["--with="], Err("--with=")),
        (&["--with", ""], Err("")),
        (&["--with", "-b"], Err("-b")),
        (&["--with", "b/r/x"], Err("b/r/x")),
        (&["--with", "/r"], Err("/r")),
        (&["--with", "b/"], Err("b/")),
        (&["--with", "b:x"], Err("b:x")),
        (&["--with", "b/r:x"], Err("b/r:x")),
    ];
    for (words, expected) in rows {
        let actual = parse_join_args(&words.iter().map(ToString::to_string).collect::<Vec<_>>());
        match expected {
            Ok(value) => assert_eq!(actual, Ok(value), "{words:?}"),
            Err(token) => {
                let reason = actual.expect_err(&format!("expected refusal for {words:?}"));
                if !token.is_empty() {
                    assert!(reason.contains(token), "{words:?}: {reason:?} does not name {token:?}");
                }
            }
        }
    }
}
