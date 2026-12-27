// codechi:test zut

use super::remote_unreachable_line;

#[test]
fn remote_unreachable_line_names_the_store() {
    for (remote, expected) in [("origin", "origin could not be read"), ("mirror", "mirror could not be read")] {
        assert_eq!(remote_unreachable_line(remote), expected, "{remote}");
    }
}
