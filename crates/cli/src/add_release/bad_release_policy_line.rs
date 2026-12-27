pub(crate) fn bad_release_policy_line(key: &str, rule: &str) -> String {
    format!(".wuji/release.toml breaks a rule at {key}: {rule}")
}
