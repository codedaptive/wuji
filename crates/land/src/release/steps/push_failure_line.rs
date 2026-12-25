use wuji_types::GitError;

pub(crate) fn push_failure_line(error: &GitError) -> String {
    error
        .stderr
        .lines()
        .find(|line| !line.trim().is_empty())
        .map_or_else(|| error.to_string(), str::to_string)
}
