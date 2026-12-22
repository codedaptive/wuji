use crate::GitObjects;
use wuji_types::Oid;

pub(crate) fn tree(g: &impl GitObjects, files: &[(&str, &[u8])]) -> Oid {
    let entries = files.iter().map(|(path, bytes)| {
        (path.to_string(), g.write_blob(bytes).unwrap())
    }).collect::<Vec<_>>();
    g.tree_of_files(&entries).unwrap()
}
