use std::slice::from_ref;

use verbs::zone_folder_move::move_zone_folder;
use wuji_types::Oid;

use super::{not_followed_line, ParentFollower};
use crate::join::RequestRun;

pub(crate) fn follow_parent(
    run: &RequestRun,
    parent: &str,
    followers: &[ParentFollower],
    from: &Oid,
    to: &Oid,
) -> Vec<String> {
    followers
        .iter()
        .map(|follower| move_zone_folder(&run.git, run.config, &follower.path, from_ref(from), to))
        .filter_map(|outcome| not_followed_line(parent, &outcome))
        .collect()
}
