use std::sync::{Mutex, PoisonError};

pub(crate) fn kept_bytes(kept: &Mutex<Vec<u8>>) -> Vec<u8> {
    kept.lock().unwrap_or_else(PoisonError::into_inner).clone()
}
