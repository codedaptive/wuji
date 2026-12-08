//! absorb_plan: which hunks of a fix have a home among the request's own commits, and what stays in the folder.
//! No unit test: it runs git; hunk_home_tests, kind_why_tests, text_why_tests, line_diff_tests and
//! line_origins_tests cover its decisions, and the absorb ZITs in crates/join/tests/absorb/main.rs cover it whole.

use super::lines::{line_diff, line_origins, new_side};
use super::{hunk_home, kind_why, text_why, HomedHunk, HunkPlace, Left, PathText, Plan};
use crate::JoinRunError;
use gitio::{Git, Oid, TreeEntryError};
use std::path::Path;

/// For each of `paths` in order, T's (the request tip `t`'s) entry against `tree`'s (the folder's snapshot), each
/// entry's kind read with tree_entry_kind. A path whose two entries are the same (both absent, or the same kind and
/// the same blob) has nothing to fold and is skipped. A path whose kinds kind_why refuses, or whose bytes text_why
/// refuses, is left whole. Otherwise each hunk of line_diff(T's bytes, the folder's) goes to its hunk_home over the
/// line origins of T's version, computed from the path's version at `base` and at each of `all` (the own commits
/// along T's first-parent line, oldest first), with `rewritable` the commits a fold may go into. A hunk with no home
/// is left with its new_side lines. A path with at least one homed hunk gets a PathText.
pub(crate) fn absorb_plan(
    git: &Git,
    base: &Oid,
    t: &Oid,
    tree: &Oid,
    paths: &[String],
    all: &[Oid],
    rewritable: &[Oid],
) -> Result<Plan, JoinRunError> {
    let t_tree = git.commit_info(t).map_err(JoinRunError::Git)?.tree;
    let mut plan = Plan { texts: Vec::new(), hunks: Vec::new(), left: Vec::new() };
    for path in paths {
        let t_kind = git.tree_entry_kind(&t_tree, Path::new(path)).map_err(JoinRunError::Git)?;
        let folder_kind = git.tree_entry_kind(tree, Path::new(path)).map_err(JoinRunError::Git)?;
        let t_blob = entry_blob(git, &t_tree, path)?;
        let folder_blob = entry_blob(git, tree, path)?;
        // A folder or nested repository has no blob to compare, so it is never taken as unchanged: kind_why leaves it.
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
            match hunk_home(&hunk, &origins, rewritable) {
                HunkPlace::Home(home) => plan.hunks.push(HomedHunk { path: path.clone(), hunk, home }),
                HunkPlace::Left(why) => {
                    let (start, count) = new_side(&hunk);
                    plan.left.push(Left {
                        path: path.clone(),
                        start: Some(start),
                        count: Some(count),
                        why: why.to_string(),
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

/// A path left whole, with no lines.
fn whole(path: &str, why: &str) -> Left {
    Left { path: path.to_string(), start: None, count: None, why: why.to_string() }
}

/// The blob at `path` in `tree`: None when the tree has no entry there or the entry is a folder or a submodule.
fn entry_blob(git: &Git, tree: &Oid, path: &str) -> Result<Option<Oid>, JoinRunError> {
    match git.tree_entry_typed(tree, Path::new(path)) {
        Ok(blob) => Ok(blob),
        Err(TreeEntryError::NotABlob { .. }) => Ok(None),
        Err(TreeEntryError::Git(error)) => Err(JoinRunError::Git(error)),
    }
}

/// `path`'s bytes at `commit`: empty when the commit has no blob there, as line_origins takes a missing version.
fn version(git: &Git, commit: &Oid, path: &str) -> Result<Vec<u8>, JoinRunError> {
    blob_bytes(git, entry_blob(git, commit, path)?)
}

/// A blob's bytes as stored; empty for no blob.
fn blob_bytes(git: &Git, blob: Option<Oid>) -> Result<Vec<u8>, JoinRunError> {
    let Some(blob) = blob else {
        return Ok(Vec::new());
    };
    Ok(git.object_bytes(&[blob]).map_err(JoinRunError::Git)?.pop().unwrap_or_default())
}

/// Each of `commits` with its version of `path`, in order.
fn versions(git: &Git, commits: &[Oid], path: &str) -> Result<Vec<(Oid, Vec<u8>)>, JoinRunError> {
    commits.iter().map(|commit| Ok((commit.clone(), version(git, commit, path)?))).collect()
}
