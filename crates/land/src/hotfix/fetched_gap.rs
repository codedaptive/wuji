//! fetched_gap: whether a remote origin someone else moved may be taken in by a hotfix's catch-up (SPEC-land 11,
//! "Step 1": F must carry the rule's `publish` names or the hotfix rule's names). fetched_gap_tests covers it.

/// None (take it in) when F lacks none of the `publish` names or none of the hotfix names. Otherwise Some(the
/// `publish` names it lacks), the names OriginUnevidenced reports.
pub(crate) fn fetched_gap(publish_lacked: Vec<String>, hotfix_lacked: &[String]) -> Option<Vec<String>> {
    if publish_lacked.is_empty() || hotfix_lacked.is_empty() {
        return None;
    }
    Some(publish_lacked)
}
