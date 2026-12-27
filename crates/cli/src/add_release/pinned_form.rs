pub(crate) fn pinned_form(version: &str, starts: &[(String, String)], policy_commit: &str, actor: &str) -> String {
    let froms: String = starts.iter().map(|(role, id)| format!(" --from {role}={id}")).collect();
    format!("ccwuji add-release --version {version}{froms} --policy-at {policy_commit} --actor {actor}")
}
