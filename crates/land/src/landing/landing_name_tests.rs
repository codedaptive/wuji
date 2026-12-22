// codechi:test zut
use super::landing_name;

#[test]
fn landing_name_is_the_zone_or_zone_slash_request() {
    let rows = [
        ("a zone squash", "land", None, "land"),
        ("a request squash", "land", Some("docs-fix"), "land/docs-fix"),
        ("a zone with a dash", "land-docs", None, "land-docs"),
    ];
    for (name, zone, request, expected) in rows {
        assert_eq!(landing_name(zone, request), expected, "{name}");
    }
}
