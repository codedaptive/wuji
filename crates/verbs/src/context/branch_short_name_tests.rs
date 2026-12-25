// codechi:test zut
use super::branch_short_name;

#[test]
fn a_checkout_branch_is_named_without_its_heads_prefix_only() {
    for (refname, expected) in [
        ("refs/heads/work-a", "work-a"),
        ("refs/heads/topic/refs/heads/x", "topic/refs/heads/x"),
        ("work-a", "work-a"),
        ("refs/tags/v1", "refs/tags/v1"),
    ] {
        assert_eq!(branch_short_name(refname), expected, "{refname}");
    }
}
