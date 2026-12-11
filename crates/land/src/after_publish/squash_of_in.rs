//! squash_of_in: the zone tip a squash commit names, read from its trailers. squash_of_in_tests covers it.

use crate::squash::{last_trailer_value, WUJI_SQUASH_REQUEST_KEY};
use oplog::{squash_of_value, OLD_ZONE_KEY, WUJI_ZONE_KEY};

pub(crate) fn squash_of_in<'a>(trailers: &'a [(String, String)], zone: &str) -> Option<&'a str> {
    if last_trailer_value(trailers, WUJI_SQUASH_REQUEST_KEY).is_some() {
        return None;
    }
    oplog::trailer_value(trailers, WUJI_ZONE_KEY, OLD_ZONE_KEY).filter(|found| *found == zone)?;
    squash_of_value(trailers)
}
