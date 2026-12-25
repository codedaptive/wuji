use crate::same_mode::same_mode;
use crate::{covered::covered, folder_move_plan::FolderMovePlan, in_cone::in_cone, object::Object, store::Store, walk_folder::walk_folder};
use std::{collections::BTreeSet, path::Path};
use wuji_api::FileSystem;
use wuji_types::{GitError, Oid, TreeEntryKind};

impl Store {
    pub(crate) fn folder_move_plan(
        &self, files: &dyn FileSystem, folder: &Path, old: &Oid, new: &Oid, receipts: &dyn Fn(&Path) -> bool,
    ) -> Result<FolderMovePlan, GitError> {
        let state = self.folder(folder)?;
        let old = self.entries(old)?;
        let new = self.entries(new)?;
        let mut plan = FolderMovePlan {
            index: state.index.as_ref().map(|id| self.entries(id)).transpose()?.unwrap_or_default(),
            ..Default::default()
        };
        let work = walk_folder(files, folder, &self.nested_folders(folder), &[])?;
        let mut removed = Vec::new();
        for path in old.keys().chain(new.keys()).collect::<BTreeSet<_>>() {
            let (before, after) = (old.get(path), new.get(path));
            if before == after {
                continue;
            }
            let index = plan.index.get(path);
            let local = work.get(path).filter(|_| index.is_some() || !covered(Some(&state.ignored), path));
            let receipt = || receipts(Path::new(path));
            match action(self, before, after, index, local, in_cone(state.sparse.as_deref(), path))? {
                Action::Keep => continue,
                Action::Removed => {
                    if receipt() {
                        removed.push(path.into());
                    }
                    continue;
                }
                Action::Untracked if receipt() => plan.receipts.push(path.into()),
                Action::Untracked | Action::Refuse => {
                    plan.refused.push(path.into());
                    continue;
                }
                Action::Write => {}
            }
            plan.writes.push((path.clone(), after.cloned()));
        }
        if !plan.refused.is_empty() || !plan.receipts.is_empty() {
            plan.receipts.extend(removed);
        }
        Ok(plan)
    }
}

enum Action {
    Keep,
    Removed,
    Refuse,
    Untracked,
    Write,
}

fn action(
    store: &Store, before: Option<&(TreeEntryKind, Oid)>, after: Option<&(TreeEntryKind, Oid)>,
    index: Option<&(TreeEntryKind, Oid)>, local: Option<&(Option<TreeEntryKind>, Vec<u8>)>, covered: bool,
) -> Result<Action, GitError> {
    if index == after {
        return Ok(match (after, local) {
            (None, Some(_)) => Action::Removed,
            _ => Action::Keep,
        });
    }
    if index != before {
        return Ok(Action::Refuse);
    }
    let ((kind, id), (walked, bytes), obstruction) = match (index, after, local) {
        (Some(_), _, _) if !covered => return Ok(Action::Write),
        (Some(_), Some(_), None) => return Ok(Action::Refuse),
        (Some(entry), _, Some(local)) => (entry, local, Action::Refuse),
        (None, Some(entry), Some(local)) => (entry, local, Action::Untracked),
        _ => return Ok(Action::Write),
    };
    match store.object(id)? {
        Object::Blob(blob) if bytes == blob && same_mode(*walked, *kind, index.is_some()) => Ok(Action::Write),
        _ => Ok(obstruction),
    }
}
