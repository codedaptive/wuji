use wuji_api::GitObjects;
use super::lines::{line_origins, new_side};
use wuji_types::{line_diff, Left, JoinRunError, Oid, TreeEntryError};
use super::{hunk_home, kind_why, text_why, HomedHunk, HunkPlace, PathText, Plan};
use std::path::Path;

#[allow(clippy::too_many_arguments)]
pub(crate) fn absorb_plan<G: ?Sized + GitObjects>(
    git: &G,
    base: &Oid,
    t: &Oid,
    tree: &Oid,
    paths: &[String],
    all: &[Oid],
    rewritable: &[Oid],
    held_why: &str,
) -> Result<Plan, JoinRunError> {
    let t_tree = git.commit_info(t).map_err(JoinRunError::Git)?.tree;
    let mut plan = Plan { texts: Vec::new(), hunks: Vec::new(), left: Vec::new() };
    for path in paths {
        let t_kind = git.tree_entry_kind(&t_tree, Path::new(path)).map_err(JoinRunError::Git)?;
        let folder_kind = git.tree_entry_kind(tree, Path::new(path)).map_err(JoinRunError::Git)?;
        let t_blob = entry_blob(git, &t_tree, path)?;
        let folder_blob = entry_blob(git, tree, path)?;
        if t_kind == folder_kind && (t_kind.is_none() || (t_blob.is_some() && t_blob == folder_blob)) {
            continue;
        }
        if let Some(why) = kind_why(t_kind, folder_kind) {
            plan.left.push(whole(path, why));
            continue;
        }
        let (t_bytes, folder_bytes) = (blob_bytes(git, t_blob)?, blob_bytes(git, folder_blob)?);
        if let Some(why) = text_why(&t_bytes, &folder_bytes) {
            plan.left.push(whole(path, why));
            continue;
        }
        let origins = line_origins(&version(git, base, path)?, &versions(git, all, path)?);
        let before = plan.hunks.len();
        for hunk in line_diff(&t_bytes, &folder_bytes) {
            match hunk_home(&hunk, &origins, rewritable, held_why) {
                HunkPlace::Home(home) => plan.hunks.push(HomedHunk { path: path.clone(), hunk, home }),
                HunkPlace::Left(why) => {
                    let (start, count) = new_side(&hunk);
                    plan.left.push(Left {
                        path: path.clone(),
                        start: Some(start),
                        count: Some(count),
                        why,
                    });
                }
            }
        }
        if plan.hunks.len() > before {
            plan.texts.push(PathText { path: path.clone(), t: t_bytes, folder: folder_bytes });
        }
    }
    Ok(plan)
}

fn whole(path: &str, why: &str) -> Left {
    Left { path: path.to_string(), start: None, count: None, why: why.to_string() }
}

fn entry_blob<G: ?Sized + GitObjects>(git: &G, tree: &Oid, path: &str) -> Result<Option<Oid>, JoinRunError> {
    match git.tree_entry_typed(tree, Path::new(path)) {
        Ok(blob) => Ok(blob),
        Err(TreeEntryError::NotABlob { .. }) => Ok(None),
        Err(TreeEntryError::Git(error)) => Err(JoinRunError::Git(error)),
    }
}

fn version<G: ?Sized + GitObjects>(git: &G, commit: &Oid, path: &str) -> Result<Vec<u8>, JoinRunError> {
    blob_bytes(git, entry_blob(git, commit, path)?)
}

fn blob_bytes<G: ?Sized + GitObjects>(git: &G, blob: Option<Oid>) -> Result<Vec<u8>, JoinRunError> {
    let Some(blob) = blob else {
        return Ok(Vec::new());
    };
    Ok(git.object_bytes(&[blob]).map_err(JoinRunError::Git)?.pop().unwrap_or_default())
}

fn versions<G: ?Sized + GitObjects>(git: &G, commits: &[Oid], path: &str) -> Result<Vec<(Oid, Vec<u8>)>, JoinRunError> {
    commits.iter().map(|commit| Ok((commit.clone(), version(git, commit, path)?))).collect()
}
