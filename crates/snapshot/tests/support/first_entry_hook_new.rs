use super::FirstEntryHook;
use std::{cell::Cell, sync::Arc};
use system_memory::Memory;

impl FirstEntryHook {
    pub fn new(files: Arc<Memory>, action: impl FnOnce(&Memory) + 'static) -> Self {
        Self { files, action: Cell::new(Some(Box::new(action))) }
    }
}
