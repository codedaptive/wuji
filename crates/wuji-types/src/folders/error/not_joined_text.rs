use std::path::Path;

pub(crate) fn not_joined_text(path: &Path, branch: &str, zone_branch: &str) -> String {
    format!(
        "{} was not removed: branch {branch} is not contained in {zone_branch}; next step: ccwuji join",
        path.display()
    )
}
