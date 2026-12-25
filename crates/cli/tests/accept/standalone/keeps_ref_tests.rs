// codechi:test zut
use super::keeps_ref::keeps_ref;

#[test]
fn only_refs_outside_refs_wuji_are_kept() {
    let rows = [
        ("refs/heads/grand 8f5301a28c0b7d1e4f6a9b2c3d5e7f8091a2b3c4", true),
        ("refs/heads/main 1ac7178f7c0b7d1e4f6a9b2c3d5e7f8091a2b3c4", true),
        ("refs/wuji/snap/work-a/1 6b2c78a7bc0b7d1e4f6a9b2c3d5e7f8091a2b3c4", false),
        ("refs/wuji/evidence/work-a bdb8ba380c0b7d1e4f6a9b2c3d5e7f8091a2b3c4", false),
    ];
    for (line, kept) in rows {
        assert_eq!(keeps_ref(line), kept, "row {line}");
    }
}
