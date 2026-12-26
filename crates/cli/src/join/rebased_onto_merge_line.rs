use wuji_types::Oid;

use super::then_moved::then_moved;

pub(crate) fn rebased_onto_merge_line(
    request_ref: &str,
    from: &Oid,
    to: &Oid,
    merge: &Oid,
    moved: Option<&str>,
) -> String {
    format!(
        "rebased: {request_ref} moved from {from} to {to}, replayed onto a new merge {merge} of the zone with its \
         partners; the folder moved with it{}",
        then_moved(moved)
    )
}
