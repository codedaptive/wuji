use std::path::Path;

use crate::Oid;

pub(crate) fn removed_refs_left_text(
    path: &Path,
    branch: &str,
    moved: &str,
    at: Option<&Oid>,
) -> String {
    format!(
        "{} was removed, but ref {moved} moved (now at {}) before branch {branch} and its snapshot ref were \
         deleted; both are left as they are; the work they hold is in the zone; next step: none needed now; \
         the harness's ref sweep deletes both once nothing holds the branch",
        path.display(),
        at.map_or("no commit", Oid::as_str)
    )
}
