// codechi:test zut

use super::no_release_policy_line;

#[test]
fn no_release_policy_line_names_the_branch_and_its_id() {
    assert_eq!(
        no_release_policy_line("main", "0123456789abcdef0123456789abcdef01234567"),
        "this repository has no .wuji/release.toml at main (0123456789abcdef0123456789abcdef01234567), so add-release \
         has no line names or remotes; nothing ran"
    );
}
