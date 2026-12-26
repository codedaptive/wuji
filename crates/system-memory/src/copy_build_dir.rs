use crate::{state::State, Node};
use std::path::Path;
use wuji_types::{ancestor_refusal, build_dir_outcome, BuildDirClone};

pub(crate) fn copy_build_dir(state: &mut State, parent: &Path, folder: &Path, dir: &str) -> BuildDirClone {
    let validation = build_dir_outcome(dir, false, false, true, None::<fn() -> Result<(), String>>);
    if matches!(validation, BuildDirClone::Refused { .. }) {
        return validation;
    }
    let ancestor = |root: &Path| {
        Path::new(dir).ancestors().skip(1).find(|part| {
            !part.as_os_str().is_empty() && matches!(state.tree.get(&root.join(part)), Some(Node::Link(_, _)))
        })
    };
    if let Some(answer) = ancestor_refusal(dir, ancestor(parent), ancestor(folder)) {
        return answer;
    }
    let from = parent.join(dir);
    let to = folder.join(dir);
    let source = state.tree.get(&from);
    let linked = matches!(source, Some(Node::Link(_, _)));
    let exists = state.tree.contains_key(&to);
    let copy = matches!(source, Some(Node::File(_, _, _) | Node::Folder(_))).then_some(|| {
        state.refuse_marked(&from).map_err(|error| format!("clonefile refused: {error}"))?;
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
