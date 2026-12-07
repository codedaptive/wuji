//! The empty evidence rule for the ZIT fixtures that land or publish through land's checked entries: both lists
//! empty, the operator's choice to require nothing, so the checked entry acts as it would with no rule to meet.
//! Each target that uses it includes this file as its `require_none` module.

use land::EvidenceRule;

pub const REQUIRE_NONE: EvidenceRule = EvidenceRule { land: Vec::new(), publish: Vec::new() };
