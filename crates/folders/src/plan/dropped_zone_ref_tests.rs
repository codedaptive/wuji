use super::dropped_zone_ref;

#[test]
fn dropped_zone_ref_names_or_refuses() {
    for (zone, expected) in [
        ("red", Some("refs/wuji/dropped/zone/red/op-3/branch")),
        ("bad/name", None),
        ("", None),
    ] {
        assert_eq!(dropped_zone_ref(zone, "op-3", "branch").ok().as_deref(), expected, "{zone:?}");
    }
}
