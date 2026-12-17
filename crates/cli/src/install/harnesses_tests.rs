// codechi:test zut
use super::HARNESSES;

#[test]
fn the_table_is_claude_codex_grok_with_their_folders_in_that_order() {
    let rows: Vec<(&str, &str, &str)> = HARNESSES.iter().map(|h| (h.name, h.folder, h.skills)).collect();
    assert_eq!(
        rows,
        vec![
            ("claude", ".claude", ".claude/skills"),
            ("codex", ".codex", ".agents/skills"),
            ("grok", ".grok", ".grok/skills"),
        ]
    );
}
