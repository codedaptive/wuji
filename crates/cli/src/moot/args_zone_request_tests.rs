// codechi:test zut
//! args_zone_request: each verb's usage form gives the zone and request it names; other verbs and forms give none.

use super::args_zone_request;

/// (verb, rest, zone, request)
type Row = (&'static str, &'static [&'static str], Option<&'static str>, Option<&'static str>);

#[test]
fn zone_and_request_from_each_verbs_arguments() {
    let rows: [Row; 16] = [
        ("squash", &["core"], Some("core"), None),
        ("squash", &["core", "--fix", "fix-1"], Some("core"), Some("fix-1")),
        ("squash", &["core", "--without", "fix-1"], Some("core"), None),
        ("squash", &["--fix", "fix-1"], None, Some("fix-1")),
        ("withdraw", &["web"], Some("web"), None),
        ("overlap", &["api"], Some("api"), None),
        ("after-publish", &["core", "--move", "web"], Some("core"), None),
        ("after-publish", &["--move", "web"], None, None),
        ("after-publish", &[], None, None),
        ("stats", &["--zone", "web"], Some("web"), None),
        ("stats", &["--zone"], None, None),
        ("folder", &["zone", "core", "/w/core"], Some("core"), None),
        ("folder", &["request", "core", "fix-1", "/w/fix-1", "--paths", "src"], Some("core"), Some("fix-1")),
        ("folder", &["drop"], None, None),
        ("join", &["core"], None, None),
        ("land", &["abc123"], None, None),
    ];
    for (verb, rest, zone, request) in rows {
        let rest: Vec<String> = rest.iter().map(ToString::to_string).collect();
        assert_eq!(
            args_zone_request(verb, &rest),
            (zone.map(str::to_string), request.map(str::to_string)),
            "{verb} {rest:?}"
        );
    }
}
