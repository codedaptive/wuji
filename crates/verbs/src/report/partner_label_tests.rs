// codechi:test zut

use super::partner_label;

#[test]
fn partner_label_cases() {
    for (zone, request, expected) in [("web", None, "web"), ("web", Some("fix-1"), "web/fix-1")] {
        assert_eq!(partner_label(zone, request), expected, "{zone} {request:?}");
    }
}
