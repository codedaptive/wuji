use std::ffi::OsStr;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

use super::{walk_ancestors, AncestorWalk, DirFd, Entry};
use wuji_types::{ancestor_link_why, ancestor_refusal, build_dir_outcome, BuildDirClone};

pub(crate) fn clone_tree(parent: &Path, folder: &Path, dir: &str) -> BuildDirClone {
    let parent_root = DirFd::open(parent);
    let folder_root = DirFd::open(folder);
    let parent_walk = look(&parent_root, dir);
    let folder_probe = look(&folder_root, dir);
    if let Some(refused) = ancestor_refusal(dir, link_of(&parent_walk), link_of(&folder_probe)) {
        return refused;
    }
    let name = Path::new(dir).file_name();
    let found = match (parent_walk, name) {
        (AncestorWalk::Reached(holder), Some(name)) => Some((holder.entry(name), name)),
        _ => None,
    };
    let in_folder = match (&folder_probe, name) {
        (AncestorWalk::Reached(holder), Some(name)) => {
            !matches!(holder.entry(name), Entry::Missing | Entry::Unseen(_))
        }
        _ => false,
    };
    let (parent_is_symlink, source) = parent_facts(found);
    let clone = source.map(|source| {
        move || {
            if let Some(why) = DirFd::NO_CLONE {
                return Err(why.to_string());
            }
            let target = clone_target(&folder_root, folder, dir)?;
            let (source, name) = source?;
            source.clone_into(&target, name)
        }
    });
    build_dir_outcome(dir, parent_is_symlink, in_folder, cfg!(windows), clone)
}

type CloneSource<'a> = Result<(DirFd, &'a OsStr), String>;

fn parent_facts(found: Option<(Entry, &OsStr)>) -> (bool, Option<CloneSource<'_>>) {
    let refused = |why: String| format!("clonefile refused: {why}");
    match found {
        Some((Entry::Dir(searched), name)) => {
            (false, Some(searched.readable().map(|source| (source, name)).map_err(refused)))
        }
        Some((Entry::File(source), name)) => (false, Some(Ok((source, name)))),
        Some((Entry::Other(why) | Entry::Unreadable(why), _)) => (false, Some(Err(refused(why)))),
        Some((Entry::Symlink, _)) => (true, None),
        Some((Entry::Missing | Entry::Unseen(_), _)) | None => (false, None),
    }
}

fn clone_target(folder_root: &io::Result<DirFd>, folder: &Path, dir: &str) -> Result<DirFd, String> {
    let target = folder.join(dir);
    let holder = target.parent().unwrap_or(folder);
    let could_not_make = |why: String| format!("could not make {}: {why}; nothing copied", holder.display());
    let made;
    let root = match folder_root {
        Ok(root) => root,
        Err(e) if e.kind() == ErrorKind::NotFound => {
            made = fs::create_dir_all(folder)
                .and_then(|()| DirFd::open(folder))
                .map_err(|e| could_not_make(e.to_string()))?;
            &made
        }
        Err(e) => return Err(format!("could not open {}: {e}; nothing copied", folder.display())),
    };
    match walk_ancestors(root, dir, true) {
        AncestorWalk::Reached(holder) => Ok(holder),
        AncestorWalk::Symlink(link) => Err(ancestor_link_why(dir, "folder's", &link)),
        AncestorWalk::Missing => Err(could_not_make("a component is not a plain name".to_string())),
        AncestorWalk::Failed(why) => Err(could_not_make(why)),
        AncestorWalk::Unopened(why) => Err(format!("clonefile refused: {why}")),
    }
}

fn look(root: &io::Result<DirFd>, dir: &str) -> AncestorWalk {
    root.as_ref().map_or(AncestorWalk::Missing, |root| walk_ancestors(root, dir, false))
}

fn link_of(walk: &AncestorWalk) -> Option<&Path> {
    match walk {
        AncestorWalk::Symlink(link) => Some(link),
        _ => None,
    }
}
