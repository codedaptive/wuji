use super::MAX_NAME_BYTES;

pub fn zone_is_valid(zone: &str) -> bool {
    !zone.is_empty()
        && zone.len() <= MAX_NAME_BYTES
        && !zone.starts_with('.')
        && zone
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}
