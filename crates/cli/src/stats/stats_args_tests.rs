// codechi:test zut
//! stats_args: no words is every zone and the default period; --zone and --since, each once in either form, are
//! returned as given; anything else is a usage reason naming what is wrong. Unit test: a plain function.

use super::stats_args;

/// The words, and the (zone, since) or the reason expected.
type Row = (&'static [&'static str], Result<(Option<&'static str>, Option<&'static str>), &'static str>);

#[test]
fn stats_args_reads_an_optional_zone_and_period() {
    let rows: &[Row] = &[
        (&[], Ok((None, None))),
        (&["--zone", "core"], Ok((Some("core"), None))),
        (&["--zone=core"], Ok((Some("core"), None))),
        (&["--since", "2d"], Ok((None, Some("2d")))),
        (&["--since=2024-02-29"], Ok((None, Some("2024-02-29")))),
        (&["--since", "nope", "--zone=core"], Ok((Some("core"), Some("nope")))),
        (&["--zone"], Err("--zone needs a value")),
        (&["--since"], Err("--since needs a value")),
        (&["--zone="], Err("--zone needs a zone name, not \"\"")),
        (&["--zone", "--json"], Err("--zone needs a zone name, not \"--json\"")),
        (&["--since", "-1d"], Err("--since needs a period, not \"-1d\"")),
        (&["--since="], Err("--since needs a period, not \"\"")),
        (&["--zone", "core", "--zone=web"], Err("--zone is given twice")),
        (&["--since=1h", "--since", "2h"], Err("--since is given twice")),
        (&["core"], Err("unknown word \"core\"")),
        (&["--sinc=1h"], Err("unknown word \"--sinc=1h\"")),
        (&["--zone", "core", "extra"], Err("unknown word \"extra\"")),
    ];
    for (words, expected) in rows {
        let words: Vec<String> = words.iter().map(ToString::to_string).collect();
        let expected = expected
            .map(|(zone, since)| (zone.map(ToString::to_string), since.map(ToString::to_string)))
            .map_err(ToString::to_string);
        assert_eq!(stats_args(&words), expected, "{words:?}");
    }
}
