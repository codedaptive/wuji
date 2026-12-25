pub(crate) fn git_failure_line(git: &wuji_types::GitError) -> String {
    let code = git.code.map_or_else(|| "with no exit code".to_string(), |code| code.to_string());
    let stderr = git.stderr.lines().next().unwrap_or("").trim();
    format!("git {} exited {code}: {stderr}", git.args.join(" "))
}
