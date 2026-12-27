// codechi:test zut

use super::no_release_policy_next;

#[test]
fn no_release_policy_next_names_the_sample_and_the_branch() {
    assert_eq!(
        no_release_policy_next("trunk"),
        "ccwuji add-release --sample develop-candidate > .wuji/release.toml, edit it, commit it to trunk, then repeat"
    );
}
