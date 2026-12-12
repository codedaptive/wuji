pub fn worktree_config_set(config_text: &str) -> bool {
    let mut extensions = false;
    let mut enabled = false;
    for raw in config_text.lines() {
        let line = raw.split(['#', ';']).next().unwrap_or_default().trim();
        if line.starts_with('[') {
            extensions = line.eq_ignore_ascii_case("[extensions]");
            continue;
        }
        if !extensions {
            continue;
        }
        let (key, value) = line.split_once('=').unwrap_or((line, "true"));
        if key.trim().eq_ignore_ascii_case("worktreeConfig") {
            enabled = matches!(value.trim().trim_matches('"').to_ascii_lowercase().as_str(), "true" | "yes" | "on" | "1");
        }
    }
    enabled
}
