//! RecordParts: the parts of a MOOT record besides the answer itself (SPEC-cli 01, "The MOOT-aware mode").
//! A bare type; moot_record_tests exercises it.

use super::{MootFacts, MootKind};

/// `version` the binary's version; `time` UTC, RFC 3339, to the second; `kinds` moot_kinds' answer; `paths` and
/// `paths_more` moot_paths'; `ops` closed_ops'; `session` CODETEAM_SESSION when set and not empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordParts {
    pub version: String,
    pub time: String,
    pub kinds: Vec<MootKind>,
    pub facts: MootFacts,
    pub paths: Vec<String>,
    pub paths_more: u64,
    pub ops: Vec<(String, &'static str)>,
    pub session: Option<String>,
}
