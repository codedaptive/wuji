// codechi:test rit
use wuji_types::AsZone;

use super::as_zone_lines;

fn entry(zone: &str, request: &str, why: &str) -> AsZone {
    AsZone { zone: zone.into(), request: request.into(), why: why.into() }
}

#[test]
fn as_zone_lines_cases() {
    let rows: Vec<(Vec<AsZone>, Vec<&str>)> = vec![
        (vec![], vec![]),
        (vec![entry("web", "fix", "joined or gone")],
            vec!["partner web/fix read as zone web's tip: joined or gone"]),
        (vec![entry("api", "build", "holds this request's own work")],
            vec!["partner api/build read as zone api's tip: holds this request's own work"]),
        (vec![entry("web", "fix", "joined or gone"), entry("api", "build", "holds this request's own work")],
            vec!["partner web/fix read as zone web's tip: joined or gone",
                 "partner api/build read as zone api's tip: holds this request's own work"]),
    ];
    for (entries, expected) in rows {
        assert_eq!(as_zone_lines(&entries), expected, "{entries:?}");
    }
}
