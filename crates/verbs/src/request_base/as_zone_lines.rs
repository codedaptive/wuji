use wuji_types::AsZone;

pub fn as_zone_lines(as_zone: &[AsZone]) -> Vec<String> {
    as_zone
        .iter()
        .map(|entry| format!("partner {0}/{1} read as zone {0}'s tip: {2}", entry.zone, entry.request, entry.why))
        .collect()
}
