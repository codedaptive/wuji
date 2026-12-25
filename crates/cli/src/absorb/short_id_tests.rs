// codechi:test rit
use wuji_types::Oid;

use super::short_id;

#[test]
fn short_id_answers() {
    let rows = [
        ("0123456789abcdef0123456789abcdef01234567", "0123456789ab"),
        ("ffffffffffff0000000000000000000000000000", "ffffffffffff"),
    ];
    for (full, short) in rows {
        assert_eq!(short_id(&Oid::parse(full).unwrap()), short, "{full}");
    }
}
