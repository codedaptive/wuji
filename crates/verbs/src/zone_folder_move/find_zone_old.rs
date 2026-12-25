use wuji_types::Oid;

use super::ZoneOld;

pub fn find_zone_old(
    index_tree: &Oid,
    tip_tree: &Oid,
    values: &[Oid],
    mut tree_of: impl FnMut(&Oid) -> Option<Oid>,
) -> ZoneOld {
    if index_tree == tip_tree {
        return ZoneOld::AtTip;
    }
    values
        .iter()
        .find(|value| tree_of(value).as_ref() == Some(index_tree))
        .map_or(ZoneOld::NoMatch, |value| ZoneOld::From(value.clone()))
}
