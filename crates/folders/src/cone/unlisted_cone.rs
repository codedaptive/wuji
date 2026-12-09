//! unlisted_cone: the folders widen_waiting must add to a cone.
//! unlisted_cone_tests covers it.

/// The folders of `cone`, in its order, that are neither in `listed` nor under a folder in it: "a/b" is under "a",
/// "ab" is not.
pub(crate) fn unlisted_cone(listed: &[String], cone: &[String]) -> Vec<String> {
    cone.iter()
        .filter(|folder| {
            !listed.iter().any(|held| {
                folder.strip_prefix(held.as_str()).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
            })
        })
        .cloned()
        .collect()
}
