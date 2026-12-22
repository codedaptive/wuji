use std::collections::{BTreeMap, BTreeSet};
use wuji_types::Oid;

pub(crate) fn history_changes<'a>(
    old: &'a BTreeMap<String, Oid>, new: &'a BTreeMap<String, Oid>,
) -> impl Iterator<Item = (&'a String, Option<&'a Oid>, Option<&'a Oid>)> {
    let paths: BTreeSet<_> = old.keys().chain(new.keys()).collect();
    paths.into_iter().filter_map(|path| {
        let before = old.get(path);
        let after = new.get(path);
        (before != after).then_some((path, before, after))
    })
}
