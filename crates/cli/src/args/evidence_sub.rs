//! Which of evidence's sub-verbs a `ccwuji evidence` line names.
//! A bare type; parse_evidence_args_tests exercises it.

/// `Add`: record one piece of evidence for a commit. `List`: read a commit's evidence and what the rule still needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvidenceSub {
    Add,
    List,
}
