// codechi:test zut
//! text_why: each row T's and the folder's bytes and the why from SPEC-join WO-join-10's "Which paths": a NUL byte
//! in the first 8000 bytes of either side makes the path not a text file.

use super::text_why;

fn nul_at(at: usize) -> Vec<u8> {
    let mut bytes = vec![b'a'; at + 10];
    bytes[at] = 0;
    bytes
}

#[test]
fn a_nul_byte_in_the_first_8000_bytes_of_either_side_is_not_text() {
    let text = b"one\ntwo\n".to_vec();
    let rows = [
        ("plain text both sides", text.clone(), text.clone(), None),
        ("a NUL at byte 0", nul_at(0), text.clone(), Some("not a text file")),
        ("a NUL at byte 7999", nul_at(7999), text.clone(), Some("not a text file")),
        ("a NUL at byte 8000 only", nul_at(8000), text.clone(), None),
        ("a NUL on the folder side only", text.clone(), nul_at(3), Some("not a text file")),
        ("two empty files", Vec::new(), Vec::new(), None),
    ];
    for (name, t, folder, expected) in rows {
        assert_eq!(text_why(&t, &folder), expected, "{name}");
    }
}
