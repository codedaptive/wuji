pub fn set_aside_line(left: &wuji_types::SetAsideLeft) -> String {
    format!("left files set aside at {}: {}; delete it yourself", left.path.display(), left.why)
}
