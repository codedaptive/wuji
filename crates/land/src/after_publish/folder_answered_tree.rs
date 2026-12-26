use std::path::{Path, PathBuf};
use wuji_api::{FileSystem, GitObjects};
use wuji_types::{path_text, EntryFacts, FsEntryKind, GitError, JoinRunError, Oid, TreeEntryKind, ZoneResolveError};

enum Answer {
    Keep,
    Replace(Oid),
    Add(Oid),
    Remove,
}

pub(crate) fn folder_answered_tree<G: ?Sized + GitObjects>(
    git: &G,
    fs: &dyn FileSystem,
    folder: &Path,
    tree: &Oid,
    files: &[PathBuf],
) -> Result<Oid, ZoneResolveError> {
    let (mut replaced, mut added, mut changed) = (Vec::new(), Vec::new(), Vec::new());
    for file in files {
        match file_answer(git, fs, folder, tree, file)? {
            Answer::Keep => {}
            Answer::Replace(blob) => replaced.push((path_text(file).map_err(ZoneResolveError::Git)?, blob)),
            Answer::Add(blob) => {
                added.push((path_text(file).map_err(ZoneResolveError::Git)?, blob));
                changed.push(file.clone());
            }
            Answer::Remove => changed.push(file.clone()),
        }
    }
    let answered = if replaced.is_empty() {
        tree.clone()
    } else {
        git.tree_with_blobs(tree, &replaced).map_err(ZoneResolveError::Git)?
    };
    if changed.is_empty() {
        return Ok(answered);
    }
    let from = git.tree_of_files(&added).map_err(ZoneResolveError::Git)?;
    git.tree_with_paths_answered(&answered, &from, &changed).map_err(ZoneResolveError::Tree)
}

fn file_answer<G: ?Sized + GitObjects>(
    git: &G,
    fs: &dyn FileSystem,
    folder: &Path,
    tree: &Oid,
    file: &Path,
) -> Result<Answer, ZoneResolveError> {
    let path = folder.join(file);
    let unread = |source| ZoneResolveError::Files(JoinRunError::FileRead { path: path.clone(), source });
    let entry = fs.entry(&path).map_err(unread)?;
    if entry.as_ref().is_some_and(|facts| facts.kind == FsEntryKind::Folder) {
        return Ok(Answer::Keep);
    }
    let held = git.tree_entry_kind(tree, file).map_err(ZoneResolveError::Git)?;
    match entry {
        None => Ok(absent_answer(held)),
        Some(EntryFacts { kind: FsEntryKind::Link, target, .. }) => {
            let target = target.unwrap_or_default();
            link_answer(git, tree, file, held, &target)
        }
        Some(_) => match fs.read(&path).map_err(unread)? {
            Some(bytes) => bytes_answer(git, tree, file, held, &bytes),
            None => Ok(absent_answer(held)),
        },
    }
    .map_err(ZoneResolveError::Git)
}

fn absent_answer(held: Option<TreeEntryKind>) -> Answer {
    if held.is_some() {
        Answer::Remove
    } else {
        Answer::Keep
    }
}

fn link_answer<G: ?Sized + GitObjects>(
    git: &G,
    tree: &Oid,
    file: &Path,
    held: Option<TreeEntryKind>,
    target: &Path,
) -> Result<Answer, GitError> {
    if held != Some(TreeEntryKind::Link) {
        return Err(refusal(file, "the folder holds a link the caller's tree does not hold"));
    }
    let blob = blob_bytes(git, tree, file)?;
    let keep = match path_text(target) {
        Ok(text) => text.as_bytes() == blob,
        Err(_) => target.as_os_str().as_encoded_bytes() == blob,
    };
    if keep {
        return Ok(Answer::Keep);
    }
    Err(refusal(file, "the caller's tree holds this link with another target"))
}

fn bytes_answer<G: ?Sized + GitObjects>(
    git: &G,
    tree: &Oid,
    file: &Path,
    held: Option<TreeEntryKind>,
    bytes: &[u8],
) -> Result<Answer, GitError> {
    match held {
        Some(TreeEntryKind::File | TreeEntryKind::ExecutableFile) => {
            if blob_bytes(git, tree, file)? == bytes {
                return Ok(Answer::Keep);
            }
            git.write_blob(bytes).map(Answer::Replace)
        }
        _ => git.write_blob(bytes).map(Answer::Add),
    }
}

fn blob_bytes<G: ?Sized + GitObjects>(git: &G, tree: &Oid, file: &Path) -> Result<Vec<u8>, GitError> {
    let blob: Vec<Oid> = git.tree_entry(tree, file)?.into_iter().collect();
    Ok(git.object_bytes(&blob)?.concat())
}

fn refusal(file: &Path, reason: &str) -> GitError {
    GitError::refusal(Vec::new(), format!("{}: {reason}", file.display()))
}
