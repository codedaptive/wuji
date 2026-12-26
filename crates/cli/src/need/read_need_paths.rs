use std::collections::{HashMap, HashSet};
use std::path::Path;

use gitio::Git;
use wuji_api::GitFolder;
use wuji_types::{check_need_paths, sparse_paths};

use super::refused_paths_report;
use verbs::report::{failure_report, repeat_head_refusal, Holder, Report};

pub fn read_need_paths(
    git: &Git,
    toplevel: &Path,
    raw: &[String],
    holder: Holder,
) -> Result<Vec<String>, Report> {
    let fail = |what: String| failure_report("need", &what);
    let checked = check_need_paths(raw);
    let Some(commit) = git.head(toplevel).map_err(|error| fail(error.to_string()))?.1 else {
        let line = format!("HEAD of the folder {} has no commit", toplevel.display());
        return Err(repeat_head_refusal("need", vec![line], holder));
    };
    let mut missing = HashSet::new();
    for clean in &checked.clean {
        if git.path_kind(&commit, Path::new(clean)).map_err(|error| fail(error.to_string()))?.is_none() {
            missing.insert(clean.clone());
        }
    }
    if checked.refused.is_empty() && missing.is_empty() {
        return Ok(checked.clean);
    }
    let mut refused: HashMap<_, _> = checked.refused.into_iter().map(|(path, error)| (path, error.reason)).collect();
    let mut placed = HashSet::new();
    Err(refused_paths_report(
        &raw.iter()
            .map(|path| (path, cleaned_or_typed(path)))
            .filter(|(_, key)| placed.insert(key.clone()))
            .filter_map(|(path, key)| {
                refused.remove_entry(path).or_else(|| {
                    missing.remove(&key).then(|| {
                        let line = format!("{path} is not in the repository at the folder's commit {}", commit.as_str());
                        (path.clone(), line)
                    })
                })
            })
            .collect::<Vec<_>>(),
        &commit,
        holder,
    ))
}

fn cleaned_or_typed(path: &str) -> String {
    sparse_paths(&[path.to_string()], &[])
        .ok()
        .and_then(|clean| clean.into_iter().next())
        .unwrap_or_else(|| path.to_string())
}
