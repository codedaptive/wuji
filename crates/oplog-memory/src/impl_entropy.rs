use crate::Memory;
use std::io;
use wuji_api::Entropy;

impl Entropy for Memory {
    fn fill(&self, bytes: &mut [u8]) -> io::Result<()> {
        let mut state = self.lock();
        if let Some(error) = state.faults.fill.take() {
            return Err(error);
        }
        if let Some(next) = state.entropy.take() {
            let supplied = next?;
            if supplied.len() != bytes.len() {
                return Err(io::ErrorKind::InvalidInput.into());
            }
            bytes.copy_from_slice(&supplied);
            return Ok(());
        }
        state.counter = state.counter.wrapping_add(1);
        for (byte, value) in bytes.iter_mut().zip(state.counter.to_le_bytes().into_iter().cycle()) {
            *byte = value;
        }
        Ok(())
    }
}
