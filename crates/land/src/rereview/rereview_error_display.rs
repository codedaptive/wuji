use std::fmt;

use wuji_types::ChangeId;

use super::RereviewError;

impl fmt::Display for RereviewError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RereviewError::Git(e) => write!(f, "git failed: {e}"),
            RereviewError::Trailers(e) => write!(f, "{e}"),
            RereviewError::NotSameChange { reviewed, reviewed_id, new, new_id } => write!(
                f,
                "not the same change: {reviewed} carries Wuji-Change-Id {}, {new} carries {}",
                id_text(reviewed_id),
                id_text(new_id)
            ),
            RereviewError::NoParent { commit } => write!(f, "{commit} has no parent to compare against"),
        }
    }
}

fn id_text(id: &Option<ChangeId>) -> &str {
    id.as_ref().map_or("none", ChangeId::as_str)
}
