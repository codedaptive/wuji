// codechi:test zut

use super::pinned_form;

#[test]
fn pinned_form_names_the_version_each_role_the_policy_and_the_actor() {
    let rows: [(&str, Vec<(String, String)>, &str, &str, &str); 2] = [
        (
            "1.3",
            vec![
                ("develop".to_string(), "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".to_string()),
                ("candidate".to_string(), "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".to_string()),
            ],
            "cccccccccccccccccccccccccccccccccccccccc",
            "bob",
            "ccwuji add-release --version 1.3 --from develop=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa --from \
             candidate=bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb --policy-at cccccccccccccccccccccccccccccccccccccccc \
             --actor bob",
        ),
        (
            "4.0",
            vec![("develop".to_string(), "dddddddddddddddddddddddddddddddddddddddd".to_string())],
            "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee",
            "zed",
            "ccwuji add-release --version 4.0 --from develop=dddddddddddddddddddddddddddddddddddddddd --policy-at \
             eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee --actor zed",
        ),
    ];
    for (version, starts, policy, actor, expected) in rows {
        assert_eq!(pinned_form(version, &starts, policy, actor), expected, "version {version}");
    }
}
