use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn history_changes<'a, V: PartialEq>(
    old: &'a BTreeMap<String, V>, new: &'a BTreeMap<String, V>,
) -> impl Iterator<Item = (&'a String, Option<&'a V>, Option<&'a V>)> {
    let paths: BTreeSet<_> = old.keys().chain(new.keys()).collect();
    paths.into_iter().filter_map(|path| {
        let before = old.get(path);
        let after = new.get(path);
        (before != after).then_some((path, before, after))
    })
}
