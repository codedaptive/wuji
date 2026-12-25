// codechi:test zut

use super::names_checkout;

#[test]
fn names_checkout_rows() {
    for (name, text, expected) in [
        (
            "checkout",
            r#"{"kind":"checkout","branch":"refs/heads/fix-1","parent":"refs/heads/main","base":"0123456789abcdef0123456789abcdef01234567","paths":[],"actor":"agent-b"}"#,
            true,
        ),
        ("checkout with a bad body", r#"{"branch":null,"kind":"checkout"}"#, true),
        (
            "zone",
            r#"{"kind":"zone","zone":"checkout","request":null,"base":"0123456789abcdef0123456789abcdef01234567","work_order_paths":[],"needed_paths":[],"parent":null}"#,
            false,
        ),
        (
            "request",
            r#"{"kind":"request","zone":"folders","request":"checkout","base":"0123456789abcdef0123456789abcdef01234567","work_order_paths":[],"needed_paths":[],"parent":null}"#,
            false,
        ),
        (
            "attempt",
            r#"{"kind":"attempt","attempt":"1","zone":"folders","request":"r1","base":"0123456789abcdef0123456789abcdef01234567","work_order_paths":[],"needed_paths":[],"parent":null}"#,
            false,
        ),
        ("no kind", r#"{"branch":"checkout"}"#, false),
        ("kind not a string", r#"{"kind":["checkout"]}"#, false),
        ("torn", r#"{"kind":"checkout","branch":"refs/he"#, false),
        ("garbage", "checkout", false),
        ("empty", "", false),
    ] {
        assert_eq!(names_checkout(text), expected, "{name}");
    }
}
