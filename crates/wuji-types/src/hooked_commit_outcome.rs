use crate::{HookedCommitRefusal, Oid};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HookedCommitOutcome {
    Committed { commit: Oid, message: String },
    Refused(HookedCommitRefusal),
}
