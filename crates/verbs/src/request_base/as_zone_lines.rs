use wuji_types::{landing_name, AsZone};

pub fn as_zone_lines(as_zone: &[AsZone]) -> Vec<String> {
    as_zone
        .iter()
        .map(|entry| {
            format!(
                "partner {} read as zone {}'s tip: {}",
                landing_name(&entry.zone, Some(&entry.request)),
                entry.zone,
                entry.why
            )
        })
        .collect()
}
