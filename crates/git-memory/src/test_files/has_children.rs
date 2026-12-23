use super::guards::Guards;
use std::path::Path;

pub(super) fn has_children(g: &Guards<'_>, path: &Path) -> bool {
    g.files.keys().chain(g.dirs.iter()).chain(g.links.keys())
        .any(|key| key != path && key.starts_with(path))
}
