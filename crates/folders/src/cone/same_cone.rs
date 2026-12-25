use std::collections::BTreeSet;

use wuji_types::drop_nested_paths;

pub(crate) fn same_cone(listed: &[String], cone: &[String]) -> bool {
    listed.iter().collect::<BTreeSet<_>>() == drop_nested_paths(cone).iter().collect::<BTreeSet<_>>()
}
