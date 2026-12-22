// codechi:test zut
use super::ChangeId;

#[test]
fn hand_written_id_gives_its_bytes() {
    let id = ChangeId::parse("zyxwvutsrqponmlkkkzzzzzzzzzzzzup").unwrap();
    assert_eq!(id.to_bytes(), [0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef, 0xff, 0, 0, 0, 0, 0, 0, 0x5a]);
}

#[test]
fn from_bytes_then_to_bytes_returns_the_input() {
    for position in 0..16 {
        for value in 0..=255 {
            let mut bytes = [0x5a; 16];
            bytes[position] = value;
            let id = ChangeId::from_bytes(bytes);
            assert_eq!(id.to_bytes(), bytes);
            assert_eq!(ChangeId::parse(id.as_str()).unwrap(), id);
        }
    }
}
