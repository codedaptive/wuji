use wuji_types::{GitError, Oid};

pub(crate) fn origin_tip(
    origin_branch: &str,
    rev_parse: impl FnOnce(&str) -> Result<Option<Oid>, GitError>,
) -> Result<Option<Oid>, GitError> {
    rev_parse(&format!("refs/heads/{origin_branch}"))
}
