//! first_unknown_zone: the first zone, in the order given, that the Wuji config does not name; the one check behind
//! `folder request`'s and `folder refresh`'s --with refusals and join's partner refusal.
//! Tested by first_unknown_zone_tests.rs.

use crate::config::Config;

/// The first of `zones`, in the order given, that is not a key of the config's zones; None when every one is.
pub(crate) fn first_unknown_zone<'a>(config: &Config, zones: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    zones.into_iter().find(|zone| !config.zones.contains_key(*zone))
}
