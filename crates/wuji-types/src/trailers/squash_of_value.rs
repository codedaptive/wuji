use super::{trailer_value, OLD_SQUASH_OF_KEY, WUJI_SQUASH_OF_KEY};

pub fn squash_of_value(pairs: &[(String, String)]) -> Option<&str> {
    trailer_value(pairs, WUJI_SQUASH_OF_KEY, OLD_SQUASH_OF_KEY)
}
