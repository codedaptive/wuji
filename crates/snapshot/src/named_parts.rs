use std::path::{Component, PathBuf};

pub(crate) fn named_parts(paths: &[PathBuf]) -> Option<Vec<Vec<String>>> {
    paths
        .iter()
        .map(|path| {
            if path.as_os_str().is_empty() {
                return None;
            }
            path.components()
                .map(|part| match part {
                    Component::Normal(name) => name.to_str().map(str::to_owned),
                    _ => None,
                })
                .collect()
        })
        .collect()
}
