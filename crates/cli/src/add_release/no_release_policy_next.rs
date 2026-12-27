pub(crate) fn no_release_policy_next(branch: &str) -> String {
    format!(
        "ccwuji add-release --sample develop-candidate > .wuji/release.toml, edit it, commit it to {branch}, then \
         repeat"
    )
}
