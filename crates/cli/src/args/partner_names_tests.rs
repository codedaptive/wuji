// codechi:test rit
use wuji_types::PartnerName;

use super::partner_names;

fn name(zone: &str, request: Option<&str>) -> PartnerName {
    PartnerName { zone: zone.to_string(), request: request.map(str::to_string) }
}

/// One row: the words, and the names and other words expected back, or a token the refusal names.
type Row = (&'static [&'static str], Result<(Vec<PartnerName>, Vec<String>), &'static str>);

#[test]
fn partner_names_cases() {
    let rows: Vec<Row> = vec![
        (&[], Ok((vec![], vec![]))),
        (&["one", "two"], Ok((vec![], vec!["one".into(), "two".into()]))),
        (
            &["before", "--with", "b", "middle", "--with=c/r2", "after", "--with", "d/r3"],
            Ok((vec![name("b", None), name("c", Some("r2")), name("d", Some("r3"))],
                vec!["before".into(), "middle".into(), "after".into()])),
        ),
        (&["--with=b"], Ok((vec![name("b", None)], vec![]))),
        (&["--with"], Err("--with")),
        (&["--with="], Err("--with=")),
        (&["--with", ""], Err("")),
        (&["--with", "-b"], Err("-b")),
        (&["--with=-b"], Err("-b")),
        (&["--with", "b/r/x"], Err("b/r/x")),
        (&["--with", "/r"], Err("/r")),
        (&["--with", "b/"], Err("b/")),
        (&["--with", "b:x"], Err("b:x")),
        (&["--with", "b/r:x"], Err("b/r:x")),
    ];
    for (words, expected) in rows {
        let actual = partner_names(&words.iter().map(ToString::to_string).collect::<Vec<_>>());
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
