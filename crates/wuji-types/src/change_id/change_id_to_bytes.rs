use super::ChangeId;

impl ChangeId {
    pub fn to_bytes(&self) -> [u8; 16] {
        let mut bytes = [0u8; 16];
        for (byte, pair) in bytes.iter_mut().zip(self.0.as_bytes().as_chunks::<2>().0) {
            *byte = ((b'z' - pair[0]) << 4) | (b'z' - pair[1]);
        }
        bytes
    }
}
