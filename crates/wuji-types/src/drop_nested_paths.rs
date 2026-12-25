pub fn drop_nested_paths(paths: &[String]) -> Vec<String> {
    paths
        .iter()
        .filter(|path| {
            !paths
                .iter()
                .any(|parent| path.strip_prefix(parent.as_str()).is_some_and(|rest| rest.starts_with('/')))
        })
        .cloned()
        .collect()
}
