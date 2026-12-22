// codechi:test zut
use super::find_harness;

#[test]
fn each_name_finds_its_harness() {
    assert_eq!(find_harness("claude").map(|h| h.folder), Some(".claude"));
    assert_eq!(find_harness("codex").map(|h| h.skills), Some(".agents/skills"));
    assert_eq!(find_harness("grok").map(|h| h.folder), Some(".grok"));
}

#[test]
fn a_name_that_is_not_exact_finds_nothing() {
    for name in ["", "Claude", "claude ", "clau", "agents", ".claude", "mcp", "cursor"] {
        assert_eq!(find_harness(name), None, "{name:?}");
    }
}
