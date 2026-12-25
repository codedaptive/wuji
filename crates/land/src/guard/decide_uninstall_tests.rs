// codechi:test zut
use super::decide_uninstall::decide_uninstall;
use wuji_types::HookState::{Foreign, Missing, Wuji};

#[test]
fn decide_uninstall_cases() {
    for (label, hooks, expected) in [
        ("empty", vec![], vec![]),
        ("no Wuji hooks", vec![("commit-msg", Missing), ("pre-push", Foreign)], vec![]),
        (
            "mixed ownership",
            vec![("pre-commit", Foreign), ("pre-push", Wuji), ("commit-msg", Missing)],
            vec!["pre-push"],
        ),
        (
            "sorted Wuji hooks",
            vec![("reference-transaction", Wuji), ("pre-push", Wuji), ("commit-msg", Wuji)],
            vec!["commit-msg", "pre-push", "reference-transaction"],
        ),
    ] {
        assert_eq!(decide_uninstall(&hooks), expected, "{label}");
    }
}
