//! same_cone: whether narrow_waiting's cone is the one a folder already lists.
//! same_cone_tests covers it.

use std::collections::BTreeSet;

/// True when `listed` and `cone` hold the same folders, their order and repeats ignored.
pub(crate) fn same_cone(listed: &[String], cone: &[String]) -> bool {
    listed.iter().collect::<BTreeSet<_>>() == cone.iter().collect::<BTreeSet<_>>()
}
