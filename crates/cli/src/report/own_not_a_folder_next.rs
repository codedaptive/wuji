//! OWN_NOT_A_FOLDER_NEXT: the next step when the verb's own request or attempt folder is not a Wuji folder.

/// Its own folder is no longer one Wuji can use, so the harness asks the zone coordinator for a new request folder.
/// Never a folder remove: `ccwuji folder remove` itself meets this refusal on such a path.
pub(crate) const OWN_NOT_A_FOLDER_NEXT: &str = "ask the zone coordinator for a new request folder";
