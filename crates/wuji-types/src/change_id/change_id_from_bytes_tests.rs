// codechi:test zut
use super::ChangeId;

#[test]
fn every_nibble_value_has_its_letter() {
    for (bytes, expected) in [
        ([0; 16], "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz"),
        ([0xff; 16], "kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk"),
        ([0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef, 0xff, 0, 0, 0, 0, 0, 0, 0x5a], "zyxwvutsrqponmlkkkzzzzzzzzzzzzup"),
    ] {
        assert_eq!(ChangeId::from_bytes(bytes).as_str(), expected, "{bytes:?}");
    }
}
