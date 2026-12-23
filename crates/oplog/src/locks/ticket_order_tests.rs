// codechi:test zut
use super::ticket_order::ticket_order;

#[test]
fn ticket_order_parses_the_number_and_nonce() {
    for (row, file, expected) in [
        (
            "lowercase nonce",
            "land.lock.wait-4-0123456789abcdef0123456789abcdef",
            Some((4_u64, 0x0123456789abcdef0123456789abcdef_u128)),
        ),
        (
            "uppercase nonce",
            "land.lock.wait-4-0123456789ABCDEF0123456789ABCDEF",
            Some((4, 0x0123456789abcdef0123456789abcdef)),
        ),
        (
            "prefix with its own .wait- uses the last one",
            "w.wait-3-x.lock.wait-7-00000000000000000000000000000002",
            Some((7, 2)),
        ),
        ("nonce of 31 chars", "land.lock.wait-4-0123456789abcdef0123456789abcde", None),
        ("nonce of 33 chars", "land.lock.wait-4-0123456789abcdef0123456789abcdef0", None),
        ("non-hex nonce", "land.lock.wait-4-0123456789abcdef0123456789abcdeg", None),
        ("non-number", "land.lock.wait-x-0123456789abcdef0123456789abcdef", None),
        ("no .wait-", "land.lock", None),
        ("no dash after the number", "land.lock.wait-4", None),
    ] {
        assert_eq!(ticket_order(file), expected, "{row}");
    }
}
