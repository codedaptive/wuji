use crate::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommitPathsOutcome {
    Committed { commit: Oid, tree: Oid },
    Same,
}
