use super::Fixture;
use wuji_api::GitObjects;
use wuji_types::Oid;

pub fn tree_of(f: &Fixture, entries: &[(&str, &[u8])]) -> Oid {
    let blobs: Vec<(String, Oid)> = entries
        .iter()
        .map(|(path, bytes)| ((*path).to_owned(), f.git.write_blob(bytes).unwrap()))
        .collect();
    f.git.tree_of_files(&blobs).unwrap()
}
