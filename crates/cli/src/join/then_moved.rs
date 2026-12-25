pub(crate) fn then_moved(moved: Option<&str>) -> String {
    moved.map_or(String::new(), |moved| format!("; {moved}"))
}
