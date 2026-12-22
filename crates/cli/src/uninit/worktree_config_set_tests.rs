// codechi:test zut
use super::worktree_config_set;

#[test]
fn worktree_config_set_cases() {
    for (text, expected) in [
        ("[extensions]\nworktreeConfig = true\n", true),
        ("[EXTENSIONS]\nWORKTREECONFIG = yes\n", true),
        ("[extensions]\nworktreeConfig = on\n", true),
        ("[extensions]\nworktreeConfig = 1\n", true),
        ("[extensions]\nworktreeConfig\n", true),
        ("[extensions]\nworktreeConfig = false\n", false),
        ("[core]\nworktreeConfig = true\n", false),
        ("[extensions]\nother = true\n", false),
        ("", false),
    ] {
        assert_eq!(worktree_config_set(text), expected, "{text:?}");
    }
}
