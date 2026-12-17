// codechi:test zut
use super::is_request_squash;

#[test]
fn is_request_squash_tells_a_request_squash_from_a_zone_squash() {
    let rows: &[(&str, &str, bool)] = &[
        (
            "request squash with all four trailers",
            "squash land\n\n- docs: tidy the readme\n\nWuji-Change-Id: 0123456789abcdef\nWuji-Zone: land\nWuji-Squash-Of: 4444444444444444444444444444444444444444\nWuji-Squash-Request: docs\n",
            true,
        ),
        (
            "zone squash",
            "squash land\n\n- docs: tidy the readme\n\nWuji-Change-Id: 0123456789abcdef\nWuji-Zone: land\nWuji-Squash-Of: 4444444444444444444444444444444444444444\n",
            false,
        ),
    ];
    for (name, message, expected) in rows {
        assert_eq!(is_request_squash(message), *expected, "row: {name}");
    }
}
