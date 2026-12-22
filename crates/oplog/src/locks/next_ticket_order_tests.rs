// codechi:test zut
use super::next_ticket_order::next_ticket_order;

#[test]
fn assigns_next_number_and_nonce_or_reports_overflow() {
    let cases = [
        ("empty", vec![], [0; 16], Some((1, 0))),
        ("one", vec![(7, u128::MAX)], [1; 16], Some((8, 0x01010101010101010101010101010101))),
        ("unordered and duplicate numbers", vec![(9, 0), (3, u128::MAX), (9, 42), (2, 99)],
            [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16],
            Some((10, 0x0102030405060708090a0b0c0d0e0f10))),
        ("overflow", vec![(1, 0), (u64::MAX, 0)], [0xff; 16], None),
        ("last number", vec![(u64::MAX - 1, 123), (4, 0)], [0xff; 16], Some((u64::MAX, u128::MAX))),
    ];
    for (name, waiting, nonce, expected) in cases {
        assert_eq!(next_ticket_order(&waiting, nonce), expected, "{name}");
    }
}
