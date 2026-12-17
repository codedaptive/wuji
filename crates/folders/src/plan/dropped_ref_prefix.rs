//! Shared by folder drop, zone restart and explicit sweep.

/// Kept request tips use `<zone>/<request>/<op id>/<leaf>` and zone tips use `zone/<zone>/<op id>`.
pub(crate) const DROPPED_REF_PREFIX: &str = "refs/wuji/dropped/";
