use super::WUJI_SQUASH_OF_KEY;

pub fn squash_of_pair(value: &str) -> (String, String) {
    (WUJI_SQUASH_OF_KEY.to_string(), value.to_string())
}
