//! A zone paused in its zone folder: after-publish left the zone's replay onto origin conflicted there, and land
//! wrote wuji-zone-replay.json in that folder's git dir (SPEC-cli 06). Finding the zone folder and reading its pause
//! (find_paused_zone, read_zone_pause, decode_zone_pause, ZONE_PAUSE_FILE), and the refusal every verb that would move zone/<z> gives
//! while the zone is paused (zone_paused_refusal, refuse_if_paused).

mod decode_zone_pause;
mod find_paused_zone;
mod paused_zone;
mod read_zone_pause;
mod refuse_if_paused;
mod zone_paused_refusal;
mod zone_pause_file;

#[cfg(test)]
mod decode_zone_pause_tests;
#[cfg(test)]
mod zone_paused_refusal_tests;

pub(crate) use decode_zone_pause::decode_zone_pause;
pub(crate) use find_paused_zone::find_paused_zone;
pub(crate) use paused_zone::PausedZone;
pub(crate) use read_zone_pause::read_zone_pause;
pub(crate) use refuse_if_paused::refuse_if_paused;
pub(crate) use zone_paused_refusal::zone_paused_refusal;
pub(crate) use zone_pause_file::ZONE_PAUSE_FILE;
