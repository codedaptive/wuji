//! OWN_FOLDER_OWNER: the owner of a move that local changes or a moved branch in the request's own folder stop.

/// The request's own folder owns what stands in the way of its move (files in the way, a request branch moved
/// elsewhere), as join, keep, resolve and restore report it.
pub(crate) const OWN_FOLDER_OWNER: &str = "this request's folder";
