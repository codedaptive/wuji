use super::PlanError;

pub fn sparse_paths(work_order_paths: &[String], needed_paths: &[String]) -> Result<Vec<String>, PlanError> {
    let mut cone = work_order_paths
        .iter()
        .chain(needed_paths)
        .map(|path| clean_path(path))
        .collect::<Result<Vec<String>, PlanError>>()?;
    if cone.is_empty() {
        return Err(PlanError {
            reason: "no sparse paths given: a folder needs at least one".to_string(),
        });
    }
    cone.sort();
    cone.dedup();
    Ok(cone)
}

fn clean_path(path: &str) -> Result<String, PlanError> {
    let refuse = |fault: &str| PlanError {
        reason: format!("sparse path {path:?} {fault}"),
    };
    if path.contains('\0') {
        return Err(refuse("holds NUL"));
    }
    if path.contains('\n') {
        return Err(refuse("holds a line break"));
    }
    if path.starts_with('/') {
        return Err(refuse("is absolute"));
    }
    let trimmed = path.trim_end_matches('/');
    if trimmed.is_empty() {
        return Err(refuse("is empty"));
    }
    if trimmed == "." {
        return Ok(trimmed.to_string());
    }
    if trimmed.split('/').any(|part| part.is_empty() || part == "." || part == "..") {
        return Err(refuse("has a \".\", \"..\" or empty component"));
    }
    if trimmed.starts_with('!') || trimmed.contains(['*', '?', '[', ']']) {
        return Err(refuse("is a git pattern"));
    }
    Ok(trimmed.to_string())
}
