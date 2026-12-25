pub fn with_moved_first(moved: Option<&str>, lines: Vec<String>) -> Vec<String> {
    moved.map(str::to_string).into_iter().chain(lines).collect()
}
