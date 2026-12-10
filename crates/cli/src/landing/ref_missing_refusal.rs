//! The refusal of a landing verb whose ref does not exist, before it wrote anything or moved a ref: squash's
//! RefMissing, and the missing integration branch of land, publish and publish-hotfix.

use super::landing_refusal;
use crate::report::Report;

/// Exit 3, outcome "refused": `refname` does not exist, nothing was written and no ref moved; the owner is the
/// repository's branches and the next step is to create `refname`, then repeat.
pub fn ref_missing_refusal(verb: &str, refname: &str) -> Report {
    landing_refusal(
        verb,
        vec![format!("{refname} does not exist; nothing was written and no ref moved")],
        "the repository's branches",
        format!("create {refname}, then repeat the same command"),
    )
}
