use std::collections::{BTreeMap, BTreeSet};

pub fn ref_moves(before: &BTreeMap<String, String>, after: &BTreeMap<String, String>) -> Vec<String> {
    before.keys().chain(after.keys()).collect::<BTreeSet<_>>().into_iter()
        .filter(|name| before.get(*name) != after.get(*name)).cloned().collect()
}
