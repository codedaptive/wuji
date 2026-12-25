pub fn keeps_ref(line: &str) -> bool {
    !line.starts_with("refs/wuji/")
}
