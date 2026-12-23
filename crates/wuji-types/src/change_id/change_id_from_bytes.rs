use super::ChangeId;

impl ChangeId {
    pub fn from_bytes(bytes: [u8; 16]) -> ChangeId {
        let text = bytes
            .iter()
            .flat_map(|byte| [byte >> 4, byte & 0x0f])
            .map(|nibble| char::from(b'z' - nibble))
            .collect();
        ChangeId(text)
    }
}
