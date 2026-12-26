use std::path::Path;

pub fn restricted_tool(folder: &Path, executable: impl Fn(&Path, &str) -> bool) -> Option<&'static str> {
    ["dan", "ccting", "ccjin", "mootx01"].into_iter().find(|name| executable(folder, name))
}
