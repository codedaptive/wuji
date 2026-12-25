pub fn cone_matches(listed: &[String], files: &[String], own: &str) -> Result<(), String> {
    let mut paths = listed.to_vec();
    paths.sort();
    if paths != ["deps".to_string(), format!("edit/{own}")] { return Err(format!("sparse paths: {paths:?}")); }
    let own_prefix = format!("edit/{own}/");
    let own_count = files.iter().filter(|path| path.starts_with(&own_prefix)).count();
    let deps_count = files.iter().filter(|path| path.starts_with("deps/")).count();
    let bad = files.iter().find(|path| path.contains('/') && !path.starts_with(&own_prefix) && !path.starts_with("deps/"));
    if own_count != 20 || deps_count != 100 || !files.iter().any(|s| s == "root.txt") || bad.is_some() {
        return Err(format!("checkout files: own {own_count}, deps {deps_count}, unexpected {bad:?}"));
    }
    Ok(())
}
