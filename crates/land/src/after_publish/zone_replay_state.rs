//! ZoneReplayState: the whole of wuji-zone-replay.json, a zone's paused replay and how far its resolve has got. A
//! declaration only; encode_zone_replay_state_tests and decode_zone_replay_state_tests exercise its layout.

use crate::after_publish::ZoneReplayPause;
use gitio::Oid;

/// What a zone folder's pause file holds: the pause, whether its conflicted files were written into the folder, and,
/// once a resolve's continued replay came out clean, the zone's new tip and the folder's tree saved before the op that
/// moves the zone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ZoneReplayState {
    /// The paused replay.
    pub pause: ZoneReplayPause,
    /// True once a resolve wrote the pause's conflicted files, with markers, into the folder.
    pub files_written: bool,
    /// The tip the zone moves to; Some exactly when folder_tree is.
    pub new_tip: Option<Oid>,
    /// The tree of the pause's tip with every resolved path taken from the folder; Some exactly when new_tip is.
    pub folder_tree: Option<Oid>,
}
