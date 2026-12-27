pub(crate) fn no_release_policy_line(branch: &str, id: &str) -> String {
    format!(
        "this repository has no .wuji/release.toml at {branch} ({id}), so add-release has no line names or remotes; \
         nothing ran"
    )
}
