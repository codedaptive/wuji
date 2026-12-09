//! GuardFile: what guard.json holds. A type alias only; parse_guard_config_tests reads both parts back.

use crate::LandRefs;

/// guard.json's branches and its chain (None when it has no "chain" key).
pub(crate) type GuardFile = (LandRefs, Option<String>);
