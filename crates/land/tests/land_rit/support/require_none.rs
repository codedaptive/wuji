//! Explicit evidence policy for RITs of landing metadata and recovery, not of evidence requirements.
use land::EvidenceRule;

pub const REQUIRE_NONE: EvidenceRule = EvidenceRule { land: Vec::new(), publish: Vec::new() };
