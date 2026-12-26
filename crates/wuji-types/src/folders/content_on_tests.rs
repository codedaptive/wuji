// codechi:test zut
use super::ContentOn;

#[test]
fn content_on_parent_differs_from_zone_and_origin() {
    let parent = ContentOn::Parent;
    let copied = parent;
    for (name, other, equal) in [
        ("zone", ContentOn::Zone, false),
        ("origin", ContentOn::Origin, false),
        ("copy", copied, true),
    ] {
        assert_eq!(parent == other, equal, "case {name}");
    }
}
