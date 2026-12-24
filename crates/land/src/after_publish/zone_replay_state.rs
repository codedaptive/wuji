use crate::after_publish::ZoneReplayPause;
use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZoneReplayState {
    pub pause: ZoneReplayPause,
    pub files_written: bool,
    pub new_tip: Option<Oid>,
    pub folder_tree: Option<Oid>,
}
