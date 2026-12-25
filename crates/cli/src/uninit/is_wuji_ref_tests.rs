// codechi:test zut
use super::is_wuji_ref;

#[test]
fn is_wuji_ref_cases() {
    for (name, expected) in [
        ("refs/heads/zone/core", true),
        ("refs/heads/req/core/task", true),
        ("refs/heads/try/core/task/1", true),
        ("refs/wuji/dropped/core/task", true),
        ("refs/wuji/kept/fix/a/op-1/branch", true),
        ("refs/heads/main", false),
        ("refs/heads/integration", false),
        ("refs/heads/zone-other/core", false),
        ("refs/tags/zone/core", false),
        ("refs/wuji-backup/a", false),
    ] {
        assert_eq!(is_wuji_ref(name), expected, "{name}");
    }
}
