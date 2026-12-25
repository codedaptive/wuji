//! nested_pins_from_vcs: ccvcslib's answer to question 20 (`nested_repository_pins`) as the pins Git::nested_pins
//! returns (nested_pins_from_vcs_tests.rs). A function rather than a From impl because a revision that is not an id
//! fails the conversion.

use crate::oid_from_revision::oid_from_revision;
use std::path::PathBuf;
use wuji_types::{GitError, NestedPin};

/// Each pin converted one for one, in the order given: its path as git gives it, its revision as an Oid. The first
/// revision that is not an id is oid_from_revision's refusal.
pub(crate) fn nested_pins_from_vcs(pins: Vec<ccvcslib::NestedPin>) -> Result<Vec<NestedPin>, GitError> {
    pins.into_iter()
        .map(|pin| Ok(NestedPin { path: PathBuf::from(pin.path), commit: oid_from_revision(pin.revision)? }))
        .collect()
}
