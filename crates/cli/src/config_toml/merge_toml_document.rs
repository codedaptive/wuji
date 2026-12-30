use std::collections::BTreeMap;

use ccutillib::config_file::ConfigFile;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    merge: Merge,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Merge {
    union_tables: BTreeMap<String, String>,
}

pub fn merge_toml_document(file: &ConfigFile) -> Option<Result<Vec<(String, String)>, String>> {
    file.read::<Document>()
        .map(|found| found.map(|document| document.merge.union_tables.into_iter().collect()))
        .map_err(|error| error.to_string())
        .transpose()
}
