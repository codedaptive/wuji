use std::path::PathBuf;
use wuji_types::Oid;

pub(crate) fn resolution_pairs(commit: &Oid, blobs: &[(PathBuf, Option<Oid>)]) -> Vec<(String, String)> {
    let resolved = blobs.iter().map(|(path, blob)| {
        let value = blob.as_ref().map_or_else(|| "none".to_string(), Oid::to_string);
        (format!("resolved {}", path.display()), value)
    });
    std::iter::once(("resolution".to_string(), commit.to_string())).chain(resolved).collect()
}
