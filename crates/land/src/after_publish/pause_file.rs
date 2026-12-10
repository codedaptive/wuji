//! PAUSE_FILE: the name of a zone's paused-replay file. A constant; no test.

/// The pause file's name in a folder's own git dir. It is not wuji-join.json, a request join's state.
pub(crate) const PAUSE_FILE: &str = "wuji-zone-replay.json";
