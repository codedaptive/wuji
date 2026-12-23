use super::{guards::Guards, has_children::has_children};
use std::path::Path;

pub(super) fn is_folder(g: &Guards<'_>, path: &Path) -> bool {
    g.dirs.contains(path) || has_children(g, path)
}
