// codechi:test zut
use crate::renamed_ref_name;

#[test]
fn only_names_under_the_old_prefixes_are_renamed() {
    for (old, expected) in [
        ("refs/mortar/heads/main", Some("refs/wuji/heads/main")),
        ("refs/mortar-backup/heads/main", Some("refs/wuji-backup/heads/main")),
        ("refs/mortar", None),
        ("refs/mortarx/a", None),
        ("refs/heads/main", None),
        ("refs/wuji/a", None),
        ("refs/wuji-backup/a", None),
    ] {
        assert_eq!(renamed_ref_name(old).as_deref(), expected, "{old}");
    }
}
