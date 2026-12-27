pub(crate) fn bad_release_policy_next(key: &str) -> String {
    format!("fix {key} in .wuji/release.toml, commit it, then repeat")
}
