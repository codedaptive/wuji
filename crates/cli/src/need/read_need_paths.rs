//! read_need_paths: the paths `ccwuji need` adds, cleaned and checked against the folder's commit before any lock,
//! so no refusal waits on `join-<zone>`. No unit test: it runs git; refused_paths_report_tests covers the report of
//! its refusals. The integration tests crates/cli/tests/status_need_runs/need.rs and need_multi_path.rs cover, with
//! the ccwuji binary as a child process in a request folder made by the landing verbs in a throwaway repository
//! (tests running real git set GIT_CONFIG_GLOBAL=/dev/null and GIT_CONFIG_NOSYSTEM=1):
//! - `.`, `./` and `.//` are exit 3 with folders' words for `.`, the lock free and record, cone and refs unchanged;
//! - a path not at the folder's commit is exit 3, and nothing changed (record, cone, refs and op log);
//! - a bad path ("../x", an absolute path) is exit 3;
//! - several paths with a bad one and a missing one: one line for each, in the order given, nothing changed;
//! - a path given twice after cleaning (`sub` and `sub/`) counts once;
//! - a folder whose HEAD has no commit: need is refused with repeat_head_refusal, exit 3, nothing changed.

use std::path::Path;

use folders::plan::sparse_paths;
use gitio::Git;

use super::refused_paths_report;
use crate::report::{failure_report, repeat_head_refusal, Report};

/// Each of `raw`, in the order given, is cleaned as folders' sparse_paths cleans a cone path (every trailing '/'
/// removed, so `./` and `.//` are `.`); a path that cleans to one already given counts once, at its first place
/// (a path cleaning refuses is compared by its raw form). A cleaning refusal is refused with the plan's reason. A
/// clean `.` is refused with the words folders' need path check gives for it; that check is crate-private to
/// folders, so the words are written here. Cleaning runs before HEAD is read, so a HEAD with no commit refuses
/// with repeat_head_refusal whatever the paths. Every other clean path must be in the tree of the commit HEAD
/// stands at, as gitio's path_kind answers; one it does not find is refused as not in the repository. Any refusal
/// is refused_paths_report of them all, in the order given. A git failure is failure_report. Reads only.
pub fn read_need_paths(git: &Git, toplevel: &Path, raw: &[String]) -> Result<Vec<String>, Report> {
    let fail = |what: String| failure_report("need", &what);
    let cleaned = cleaned_once(raw)?;
    let Some(commit) = git.head(toplevel).map_err(|error| fail(error.to_string()))?.1 else {
        let line = format!("HEAD of the folder {} has no commit", toplevel.display());
        return Err(repeat_head_refusal("need", vec![line]));
    };
    let mut clean_paths = Vec::new();
    let mut refusals = Vec::new();
    for entry in cleaned {
        match entry {
            Err(refusal) => refusals.push(refusal),
            Ok(clean) if clean == "." => refusals.push((
                clean,
                "need path \".\" is \".\", the whole tree: need adds a path inside the tree".to_string(),
            )),
            Ok(clean) => match git.path_kind(&commit, Path::new(&clean)).map_err(|error| fail(error.to_string()))? {
                Some(_) => clean_paths.push(clean),
                None => {
                    let line = format!("{clean} is not in the repository at the folder's commit {}", commit.as_str());
                    refusals.push((clean, line));
                }
            },
        }
    }
    if refusals.is_empty() {
        Ok(clean_paths)
    } else {
        Err(refused_paths_report(&refusals, &commit))
    }
}

/// A path cleaned, or its raw form and the plan's reason for refusing it.
type Cleaned = Result<String, (String, String)>;

/// Each of `raw` cleaned, or its raw form and the plan's reason; a path whose cleaned form (or raw form, when
/// refused) is already in the list is left out.
fn cleaned_once(raw: &[String]) -> Result<Vec<Cleaned>, Report> {
    let mut cleaned: Vec<Cleaned> = Vec::new();
    for path in raw {
        let entry = match sparse_paths(std::slice::from_ref(path), &[]) {
            Ok(clean) => Ok(clean
                .into_iter()
                .next()
                .ok_or_else(|| failure_report("need", &format!("the path {path:?} cleaned to no path")))?),
            Err(error) => Err((path.clone(), error.reason)),
        };
        let key = |item: &Cleaned| match item {
            Ok(clean) => clean.clone(),
            Err((path, _)) => path.clone(),
        };
        if !cleaned.iter().any(|item| key(item) == key(&entry)) {
            cleaned.push(entry);
        }
    }
    Ok(cleaned)
}
