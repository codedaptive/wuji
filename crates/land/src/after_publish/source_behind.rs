use crate::after_publish::AfterPublishError;
use gitio::{Git, Oid};

pub(crate) fn source_behind(git: &Git, source: &Oid, earlier: &Oid) -> Result<bool, AfterPublishError> {
    for commit in [source, earlier] {
        if git.rev_parse(commit.as_str()).map_err(AfterPublishError::Git)?.is_none() {
            return Ok(false);
        }
    }
    git.is_ancestor(source, earlier).map_err(AfterPublishError::Git)
}
