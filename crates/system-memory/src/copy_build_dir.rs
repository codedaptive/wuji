use crate::{denied::DENIED, state::State, Node};
use std::path::Path;
use wuji_types::{
    ancestor_refusal, build_dir_outcome, clone_folder_not_opened, clone_holder_not_made, clonefile_refused,
    BuildDirClone,
};

pub(crate) fn copy_build_dir(state: &mut State, parent: &Path, folder: &Path, dir: &str) -> BuildDirClone {
    let validation = build_dir_outcome(dir, false, false, true, None::<fn() -> Result<(), String>>);
    if matches!(validation, BuildDirClone::Refused { .. }) {
        return validation;
    }
    let ancestor = |root: &Path| {
        Path::new(dir).ancestors().skip(1).find(|part| {
            let path = root.join(part);
            !part.as_os_str().is_empty()
                && matches!(state.tree.get(&path), Some(Node::Link(_, _)))
                && path.parent().and_then(|parent| state.first_marked(parent)).is_none()
        })
    };
    if let Some(answer) = ancestor_refusal(dir, ancestor(parent), ancestor(folder)) {
        return answer;
    }
    let from = parent.join(dir);
    let to = folder.join(dir);
    let holder = to.parent().unwrap_or(folder);
    let source_hidden = from.parent().and_then(|parent| state.first_marked(parent)).is_some();
    let source = state.tree.get(&from).filter(|_| !source_hidden);
    let linked = matches!(source, Some(Node::Link(_, _)));
    let exists = state.tree.contains_key(&to) && state.first_marked(holder).is_none();
    let copy = matches!(source, Some(Node::File(_, _, _) | Node::Folder(_))).then_some(|| {
        refuse_marks(state, &from, folder, holder)?;
        let mut entries = Vec::new();
        for (path, node) in &state.tree {
            if path.starts_with(&from) && !matches!(node, Node::Link(_, _)) {
                let mut dest = to.clone();
                dest.extend(path.iter().skip(from.iter().count()));
                entries.push((dest, node.clone()));
            }
        }
        state.parents(&to).map_err(|error| error.to_string())?;
        state.tree.extend(entries);
        Ok(())
    });
    build_dir_outcome(dir, linked, exists, true, copy)
}

fn refuse_marks(state: &State, from: &Path, folder: &Path, holder: &Path) -> Result<(), String> {
    match state.first_marked(holder) {
        Some(marked) if folder.starts_with(&marked) => Err(clone_folder_not_opened(folder, DENIED)),
        Some(marked) if marked == holder => Err(clonefile_refused(DENIED)),
        Some(_) => Err(clone_holder_not_made(holder, DENIED)),
        None => state.refuse_marked(from).map_err(|_| clonefile_refused(DENIED)),
    }
}
