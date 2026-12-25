use wuji_types::drop_nested_paths;

pub(crate) fn sparse_normalize(
    listed: &[String], paths: &[String], tracked: &dyn Fn(&str) -> bool,
) -> Result<Vec<String>, String> {
    for path in paths {
        if path.starts_with('/') {
            return Err("fatal: specify directories rather than patterns (no leading slash)".into());
        }
        if path.starts_with('!') {
            return Err("fatal: specify directories rather than patterns.  If your directory starts with a '!', pass \
                --skip-checks".into());
        }
        if path.contains(['*', '?', '[', ']']) {
            return Err("fatal: specify directories rather than patterns.  If your directory really has any of \
                '*?[]\\' in it, pass --skip-checks".into());
        }
    }
    for path in paths {
        if tracked(path) {
            return Err(format!(
                "fatal: '{path}' is not a directory; to treat it as a directory anyway, rerun with --skip-checks"
            ));
        }
    }
    let mut cone = listed.to_vec();
    for path in paths {
        let trimmed = path.trim_matches([' ', '\t']).trim_end_matches('/');
        let normal = normal_path(trimmed).ok_or_else(|| format!("fatal: could not normalize path {trimmed}"))?;
        if !normal.is_empty() {
            cone.push(normal);
        }
    }
    cone.sort();
    cone.dedup();
    Ok(drop_nested_paths(&cone))
}

fn normal_path(path: &str) -> Option<String> {
    let mut parts: Vec<&str> = Vec::new();
    let mut open = false;
    for part in path.split('/') {
        match part {
            "" => {}
            "." => open = true,
            ".." => {
                parts.pop()?;
                open = true;
            }
            name => {
                parts.push(name);
                open = false;
            }
        }
    }
    let joined = parts.join("/");
    Some(if open && !joined.is_empty() { joined + "/" } else { joined })
}
