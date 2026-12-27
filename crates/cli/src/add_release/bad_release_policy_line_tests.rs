// codechi:test zut

use super::bad_release_policy_line;

#[test]
fn bad_release_policy_line_names_the_key_and_the_rule() {
    for (key, rule, expected) in [
        (
            "publish.remotes",
            "each remote is one this clone has",
            ".wuji/release.toml breaks a rule at publish.remotes: each remote is one this clone has",
        ),
        ("version", "version is 1", ".wuji/release.toml breaks a rule at version: version is 1"),
    ] {
        assert_eq!(bad_release_policy_line(key, rule), expected, "{key}");
    }
}
