// codechi:test zut
//! utc_seconds: the savings line's time form read to the second, before 1970 negative, and anything else None.
//! Unit test: a plain function. Dates themselves are covered by since_cutoff_tests.

use super::utc_seconds;

#[test]
fn utc_seconds_reads_the_time_form() {
    let rows: &[(&str, Option<i64>)] = &[
        ("1970-01-01T00:00:00Z", Some(0)),
        ("2024-02-29T12:34:56Z", Some(1_709_210_096)),
        ("2999-01-01T00:00:00Z", Some(32_472_144_000)),
        ("1969-12-31T23:59:59Z", Some(-1)),
        ("2024-02-29T23:59:59Z", Some(1_709_251_199)),
        ("2024-02-29T24:00:00Z", None),
        ("2024-02-29T12:60:00Z", None),
        ("2024-02-29T12:00:60Z", None),
        ("2024-02-29 12:34:56Z", None),
        ("2024-02-29T12:34:56", None),
        ("2024-02-29T12:34:56+00:00", None),
        ("2024-02-29T1a:34:56Z", None),
        ("2024-02-29", None),
        ("", None),
    ];
    for (text, expected) in rows {
        assert_eq!(utc_seconds(text), *expected, "{text}");
    }
}
