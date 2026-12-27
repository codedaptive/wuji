// codechi:test zut

use super::bad_release_policy_next;

#[test]
fn bad_release_policy_next_names_the_key() {
    for (key, expected) in [
        ("line.base", "fix line.base in .wuji/release.toml, commit it, then repeat"),
        ("publish.remotes", "fix publish.remotes in .wuji/release.toml, commit it, then repeat"),
    ] {
        assert_eq!(bad_release_policy_next(key), expected, "{key}");
    }
}
