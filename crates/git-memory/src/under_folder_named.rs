pub(crate) fn under_folder_named(names: &[String], path: &str) -> bool {
    let path = format!("/{path}");
    names.iter().any(|name| path.contains(&format!("/{name}/")))
}
