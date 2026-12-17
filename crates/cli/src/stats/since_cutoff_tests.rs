// codechi:test zut
//! since_cutoff: the default 7 days, `<n>d` and `<n>h` back from now, a real date at 00:00 UTC, a start before 1970
//! held at 0, and every other word refused. Unit test: a plain function given its `now`.

use super::since_cutoff;

/// 2024-03-10T00:00:00Z.
const NOW: u64 = 1_710_028_800;

#[test]
fn since_cutoff_reads_the_period() {
    let refused = |word: &str| Err(format!("--since takes <n>d, <n>h or YYYY-MM-DD, not {word:?}"));
    let rows: Vec<(Option<&str>, u64, Result<u64, String>)> = vec![
        (None, NOW, Ok(1_709_424_000)),
        (Some("3h"), NOW, Ok(1_710_018_000)),
        (Some("2d"), NOW, Ok(1_709_856_000)),
        (Some("0d"), NOW, Ok(1_710_028_800)),
        (Some("123456789d"), NOW, Ok(0)),
        (None, 100, Ok(0)),
        (Some("2024-02-29"), NOW, Ok(1_709_164_800)),
        (Some("2000-02-29"), NOW, Ok(951_782_400)),
        (Some("1969-12-31"), NOW, Ok(0)),
        (Some("2023-02-29"), NOW, refused("2023-02-29")),
        (Some("1900-02-29"), NOW, refused("1900-02-29")),
        (Some("2024-04-31"), NOW, refused("2024-04-31")),
        (Some("2024-13-01"), NOW, refused("2024-13-01")),
        (Some("2024-00-10"), NOW, refused("2024-00-10")),
        (Some("2024-2-29"), NOW, refused("2024-2-29")),
        (Some("x"), NOW, refused("x")),
        (Some("7"), NOW, refused("7")),
        (Some("-1d"), NOW, refused("-1d")),
        (Some("+1d"), NOW, refused("+1d")),
        (Some("d"), NOW, refused("d")),
        (Some("1w"), NOW, refused("1w")),
    ];
    for (word, now, expected) in rows {
        assert_eq!(since_cutoff(word, now), expected, "{word:?} at {now}");
    }
}
