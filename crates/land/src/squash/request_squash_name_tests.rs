// codechi:test zut
use super::request_squash_name;

#[test]
fn request_squash_name_reads_the_last_request_trailer_of_the_trailer_block() {
    let rows: &[(&str, &str, Option<&str>)] = &[
        (
            "request trailer last",
            "squash land\n\n- docs: tidy\n\nWuji-Change-Id: abc\nWuji-Squash-Request: docs\n",
            Some("docs"),
        ),
        (
            "among other Wuji trailers",
            "squash land\n\nWuji-Change-Id: abc\nWuji-Squash-Request: docs\nWuji-Zone: land\nWuji-Squash-Of: 1111\n",
            Some("docs"),
        ),
        ("lowercase key", "squash land\n\nwuji-squash-request: docs\n", Some("docs")),
        (
            "two values give the last",
            "squash land\n\nWuji-Squash-Request: first\nWuji-Zone: land\nWuji-Squash-Request: second\n",
            Some("second"),
        ),
        (
            "key only in the body",
            "squash land\n\nWuji-Squash-Request: docs\n\nWuji-Zone: land\n",
            None,
        ),
        ("subject-only message", "Wuji-Squash-Request: docs\n", None),
        ("Wuji-Request alone", "squash land\n\nWuji-Request: x\n", None),
        ("Wuji-Squash-Of only", "squash land\n\nWuji-Squash-Of: 1111\n", None),
    ];
    for (name, message, expected) in rows {
        assert_eq!(request_squash_name(message).as_deref(), *expected, "row: {name}");
    }
}
